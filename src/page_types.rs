//! The TypeScript of the pages that `#[derive(Page)]` and `#[derive(SharedProps)]` register:
//! `wayfinder/pages.ts`, with a type for each page, the types their props use, `SharedData`, and
//! `PageProps`, which finds a page's props by its component.

use std::any::{TypeId, type_name};
use std::collections::{BTreeMap, HashSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use ts_rs::{Config, TS, TypeVisitor};

use crate::typescript::{HEADER, comment, property, quote};

/// The file the page types are written to, relative to the output directory.
pub(crate) const FILE: &str = "wayfinder/pages.ts";

/// The names the file gives its own types, which no page or type of the application may have.
/// `SharedData` is taken even without shared props, so adding them later renames nothing.
const RESERVED: [&str; 3] = ["PageProps", "PagePropsByComponent", "SharedData"];

/// The prop Inertia itself shares with every page. The props an application adds next to its
/// `SharedProps`, such as laravel-rust-localization's, are its own and not known here.
const INERTIA_SHARED: &str = "errors";

/// A page or the application's shared props, as the derive macros register them.
#[doc(hidden)]
#[derive(Debug)]
pub struct Registered {
    component: Option<&'static str>,
    rust_name: &'static str,
    docs: &'static str,
    describe: fn(&mut Fields<'_>),
}

impl Registered {
    /// A page with its component, such as `users/Index`.
    #[must_use]
    pub const fn page(
        component: &'static str,
        rust_name: &'static str,
        docs: &'static str,
        describe: fn(&mut Fields<'_>),
    ) -> Self {
        Self {
            component: Some(component),
            rust_name,
            docs,
            describe,
        }
    }

    /// The props every page shares.
    #[must_use]
    pub const fn shared(rust_name: &'static str, docs: &'static str, describe: fn(&mut Fields<'_>)) -> Self {
        Self {
            component: None,
            rust_name,
            docs,
            describe,
        }
    }
}

inventory::collect!(Registered);

/// The props of one page, as its derive describes them field by field.
#[doc(hidden)]
#[derive(Debug)]
pub struct Fields<'a> {
    types: &'a mut Types,
    fields: Vec<Field>,
}

impl Fields<'_> {
    /// A prop named `name` of type `T`, which the page always receives.
    pub fn add<T: TS + ?Sized + 'static>(&mut self, name: &'static str, docs: &'static str) {
        self.push::<T>(name, false, docs);
    }

    /// A prop named `name` of type `T`, which the page may not receive.
    pub fn add_optional<T: TS + ?Sized + 'static>(&mut self, name: &'static str, docs: &'static str) {
        self.push::<T>(name, true, docs);
    }

    fn push<T: TS + ?Sized + 'static>(&mut self, name: &'static str, is_optional: bool, docs: &'static str) {
        self.types.visit::<T>();
        T::visit_dependencies(&mut *self.types);
        T::visit_generics(&mut *self.types);
        self.fields.push(Field {
            name,
            is_optional,
            ty: T::name(&self.types.config),
            docs,
        });
    }
}

#[derive(Debug)]
struct Field {
    name: &'static str,
    is_optional: bool,
    ty: String,
    docs: &'static str,
}

/// Every named type the props use, by its TypeScript name.
struct Types {
    config: Config,
    seen: HashSet<TypeId>,
    declared: BTreeMap<String, Declared>,
    problems: Vec<String>,
}

impl fmt::Debug for Types {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Types")
            .field("declared", &self.declared.keys())
            .field("problems", &self.problems)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
struct Declared {
    rust_name: &'static str,
    declaration: String,
}

impl TypeVisitor for Types {
    fn visit<T: TS + ?Sized + 'static>(&mut self) {
        // Primitives and the standard library's types have no declaration of their own.
        if T::output_path().is_none() || !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        let name = T::ident(&self.config);
        let declaration = format!("{}export {}", T::docs().unwrap_or_default(), T::decl(&self.config));
        let rust_name = type_name::<T>();
        match self.declared.get(&name) {
            // The same generic type, used with other arguments, declares itself alike.
            Some(earlier) if earlier.declaration == declaration => {}
            Some(earlier) => self.problems.push(format!(
                "`{}` and `{rust_name}` share the TypeScript name `{name}`: rename one with `#[ts(rename = \"..\")]`",
                earlier.rust_name
            )),
            None => {
                self.declared.insert(name, Declared { rust_name, declaration });
            }
        }
        T::visit_dependencies(self);
    }
}

/// What the registered pages come to.
#[derive(Debug, Default)]
pub(crate) struct PageTypes {
    /// The contents of [`FILE`], unless no page is registered.
    pub(crate) file: Option<String>,
    /// Each page's component, with the Rust type that names it.
    pub(crate) components: Vec<(&'static str, &'static str)>,
    /// Why nothing may be written, such as two types with one name.
    pub(crate) problems: Vec<String>,
}

/// The TypeScript of the pages and shared props the application registers.
pub(crate) fn render() -> PageTypes {
    render_from(inventory::iter::<Registered>)
}

fn render_from<'a>(registered: impl IntoIterator<Item = &'a Registered>) -> PageTypes {
    let Described {
        mut types,
        pages,
        shared,
    } = describe(registered);
    if pages.is_empty() && shared.is_none() {
        return PageTypes {
            problems: types.problems,
            ..PageTypes::default()
        };
    }

    let mut named = BTreeMap::new();
    let mut declarations = Vec::new();
    for (component, (registered, fields)) in &pages {
        let name = type_name_of(component);
        if RESERVED.contains(&name.as_str()) {
            types.problems.push(format!(
                "`{}` would be named `{name}`, which the generated file needs for itself: give the page another component",
                registered.rust_name
            ));
        }
        if let Some(earlier) = named.insert(name.clone(), registered.rust_name) {
            types.problems.push(format!(
                "`{earlier}` and `{}` share the TypeScript name `{name}`: give one page another component",
                registered.rust_name
            ));
        }
        types
            .problems
            .extend(shadowed_props(component, registered, fields, shared.as_ref()));
        let docs = match registered.docs {
            "" => format!("The props of the page `{component}`."),
            docs => docs.to_owned(),
        };
        declarations.push(declaration(&name, &docs, fields));
    }
    if let Some((registered, fields)) = &shared {
        let docs = match registered.docs {
            "" => "The props every page receives.",
            docs => docs,
        };
        named.insert("SharedData".to_owned(), registered.rust_name);
        declarations.push(declaration("SharedData", docs, fields));
    }
    types.problems.extend(clashing_type_names(&types.declared, &named));
    let file = file(&types.declared, &declarations, pages.keys().copied());

    PageTypes {
        file: Some(file),
        components: pages
            .iter()
            .map(|(component, (registered, _))| (*component, registered.rust_name))
            .collect(),
        problems: types.problems,
    }
}

/// Why each prop of the page `component` that is named like a shared prop can't be: Inertia lays a page's props over
/// the shared ones.
fn shadowed_props(
    component: &str,
    page: &Registered,
    fields: &[Field],
    shared_props: Option<&(&Registered, Vec<Field>)>,
) -> Vec<String> {
    fields
        .iter()
        .filter_map(|field| {
            let sharer = if field.name == INERTIA_SHARED {
                "Inertia shares with every page for the validation errors".to_owned()
            } else if let Some((shared, shared_fields)) = shared_props
                && shared_fields.iter().any(|shared| shared.name == field.name)
            {
                format!("`{}` shares with the pages", shared.rust_name)
            } else {
                return None;
            };
            Some(format!(
                "`{}`, the page `{component}`, has the prop `{}`, which {sharer}: Inertia lays a page's props over the \
                 shared ones, so the page would get its own instead; rename the page's prop",
                page.rust_name, field.name
            ))
        })
        .collect()
}

/// Why each type the props use can't keep its TypeScript name: a page or `SharedData` has it, or the file needs it for
/// itself.
fn clashing_type_names(declared: &BTreeMap<String, Declared>, named: &BTreeMap<String, &str>) -> Vec<String> {
    declared
        .iter()
        .filter_map(|(name, declared)| {
            if let Some(rust_name) = named.get(name) {
                Some(format!(
                    "`{rust_name}` and `{}` share the TypeScript name `{name}`: rename the type with `#[ts(rename = \"..\")]`",
                    declared.rust_name
                ))
            } else if RESERVED.contains(&name.as_str()) {
                Some(format!(
                    "`{}` has the TypeScript name `{name}`, which the generated file needs for itself: rename the type \
                     with `#[ts(rename = \"..\")]`",
                    declared.rust_name
                ))
            } else {
                None
            }
        })
        .collect()
}

/// The contents of [`FILE`]: the types the props use, the declarations of the pages and shared props, and the lookup
/// by component.
fn file<'a>(
    declared: &BTreeMap<String, Declared>,
    declarations: &[String],
    components: impl Iterator<Item = &'a str>,
) -> String {
    let mut file = format!("{HEADER}\n// The props of the Inertia pages, from the Rust types their handlers render.\n");
    for declared in declared.values() {
        let _ = write!(file, "\n{}\n", declared.declaration);
    }
    for declaration in declarations {
        let _ = write!(file, "\n{declaration}");
    }
    file.push_str("\n/** Each page's props, by the page's component. */\nexport type PagePropsByComponent = {\n");
    for component in components {
        let _ = writeln!(file, "    {}: {};", quote(component), type_name_of(component));
    }
    file.push_str(
        "};\n\n/** The props of the page `Component`, such as `PageProps<'users/Index'>`. */\n\
         export type PageProps<Component extends keyof PagePropsByComponent> = PagePropsByComponent[Component];\n",
    );

    file
}

/// The registered pages and shared props, with their fields and every type those use.
struct Described<'a> {
    types: Types,
    pages: BTreeMap<&'static str, (&'a Registered, Vec<Field>)>,
    shared: Option<(&'a Registered, Vec<Field>)>,
}

fn describe<'a>(registered: impl IntoIterator<Item = &'a Registered>) -> Described<'a> {
    let mut described = Described {
        types: Types {
            config: Config::new().with_large_int("number"),
            seen: HashSet::new(),
            declared: BTreeMap::new(),
            problems: Vec::new(),
        },
        pages: BTreeMap::new(),
        shared: None,
    };

    for registered in registered {
        let mut fields = Fields {
            types: &mut described.types,
            fields: Vec::new(),
        };
        (registered.describe)(&mut fields);
        let fields = fields.fields;
        let earlier = match registered.component {
            Some(component) => described
                .pages
                .insert(component, (registered, fields))
                .map(|(earlier, _)| {
                    format!(
                        "`{}` and `{}` are both the page `{component}`",
                        earlier.rust_name, registered.rust_name
                    )
                }),
            None => described.shared.replace((registered, fields)).map(|(earlier, _)| {
                format!(
                    "`{}` and `{}` both derive `SharedProps`: an application shares one set of props",
                    earlier.rust_name, registered.rust_name
                )
            }),
        };
        described.types.problems.extend(earlier);
    }
    described
}

/// `export type Name = { .. };` with a line for each prop.
fn declaration(name: &str, docs: &str, fields: &[Field]) -> String {
    let mut declaration = format!("{}export type {name} = {{\n", doc_comment(docs, ""));
    for field in fields {
        let optional = if field.is_optional { "?" } else { "" };
        let _ = writeln!(
            declaration,
            "{}    {}{optional}: {};",
            doc_comment(field.docs, "    "),
            property(field.name),
            field.ty
        );
    }
    declaration.push_str("};\n");
    declaration
}

/// A `JSDoc` comment, indented by `indent`, or nothing for no text.
fn doc_comment(text: &str, indent: &str) -> String {
    match text.lines().collect::<Vec<_>>().as_slice() {
        [] => String::new(),
        [line] => format!("{indent}/** {} */\n", comment(line)),
        lines => {
            let mut doc = format!("{indent}/**\n");
            for line in lines {
                let _ = match comment(line).as_str() {
                    "" => writeln!(doc, "{indent} *"),
                    line => writeln!(doc, "{indent} * {line}"),
                };
            }
            let _ = writeln!(doc, "{indent} */");
            doc
        }
    }
}

/// `users/Index` as `UsersIndex`, `super-admin/theme` as `SuperAdminTheme`.
fn type_name_of(component: &str) -> String {
    let name: String = component
        .split(|character: char| !character.is_alphanumeric())
        .flat_map(|word| {
            let mut characters = word.chars();
            characters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(characters)
        })
        .collect();
    if name.starts_with(|first: char| first.is_alphabetic()) {
        name
    } else {
        format!("Page{name}")
    }
}

/// The components without a page in `pages`, the directory Inertia resolves them in.
pub(crate) fn without_page(pages: &Path, components: Vec<(String, String)>) -> Vec<(String, String)> {
    components
        .into_iter()
        .filter(|(component, _)| {
            !PAGE_EXTENSIONS
                .iter()
                .any(|extension| pages.join(format!("{component}.{extension}")).is_file())
        })
        .collect()
}

/// The extensions of the page components Inertia's adapters resolve.
pub(crate) const PAGE_EXTENSIONS: [&str; 6] = ["tsx", "jsx", "ts", "js", "vue", "svelte"];

#[cfg(test)]
mod tests {
    use super::*;

    mod first {
        #[derive(serde::Serialize, ts_rs::TS)]
        pub(super) struct Role {
            pub(super) name: String,
        }
    }

    mod second {
        #[derive(serde::Serialize, ts_rs::TS)]
        pub(super) struct Role {
            pub(super) id: i64,
        }
    }

    /// A type named like the page `users/Index`.
    #[derive(serde::Serialize, ts_rs::TS)]
    struct UsersIndex {
        total: u32,
    }

    fn first_role(fields: &mut Fields<'_>) {
        fields.add::<first::Role>("role", "");
    }

    fn second_role(fields: &mut Fields<'_>) {
        fields.add::<Vec<second::Role>>("roles", "");
    }

    fn same_index(fields: &mut Fields<'_>) {
        fields.add::<UsersIndex>("index", "");
    }

    fn nothing(_: &mut Fields<'_>) {}

    fn links(fields: &mut Fields<'_>) {
        fields.add::<String>("links", "");
        fields.add::<String>("user", "");
    }

    fn tabs(fields: &mut Fields<'_>) {
        fields.add::<String>("tabs", "");
        fields.add::<Option<String>>("links", "");
    }

    fn page(component: &'static str, rust_name: &'static str, describe: fn(&mut Fields<'_>)) -> Registered {
        Registered::page(component, rust_name, "", describe)
    }

    #[test]
    fn nothing_is_written_without_pages() {
        let types = render_from(&[]);
        assert!(types.file.is_none());
        assert_eq!(types.components, []);
        assert_eq!(types.problems, Vec::<String>::new());
    }

    #[test]
    fn two_types_with_one_typescript_name_are_named() {
        let registered = [
            page("roles/Show", "app::roles::Show", first_role),
            page("roles/Index", "app::roles::Index", second_role),
        ];

        assert_eq!(
            render_from(&registered).problems,
            [format!(
                "`{}` and `{}` share the TypeScript name `Role`: rename one with `#[ts(rename = \"..\")]`",
                type_name::<first::Role>(),
                type_name::<second::Role>()
            )]
        );
    }

    #[test]
    fn a_page_cant_hide_a_shared_prop() {
        let registered = [
            Registered::shared("app::Shared", "", links),
            page("monitor/Overview", "monitor::OverviewPage", tabs),
            page("users/Index", "app::users::Index", nothing),
        ];

        assert_eq!(
            render_from(&registered).problems,
            [
                "`monitor::OverviewPage`, the page `monitor/Overview`, has the prop `links`, which `app::Shared` shares \
                 with the pages: Inertia lays a page's props over the shared ones, so the page would get its own \
                 instead; rename the page's prop"
            ]
        );
    }

    fn errors(fields: &mut Fields<'_>) {
        fields.add::<String>("errors", "");
    }

    #[test]
    fn a_page_cant_hide_the_validation_errors_inertia_shares() {
        let registered = [page("users/Create", "app::users::CreatePage", errors)];

        assert_eq!(
            render_from(&registered).problems,
            [
                "`app::users::CreatePage`, the page `users/Create`, has the prop `errors`, which Inertia shares with \
                 every page for the validation errors: Inertia lays a page's props over the shared ones, so the page \
                 would get its own instead; rename the page's prop"
            ]
        );
    }

    #[test]
    fn a_component_belongs_to_one_page() {
        let registered = [
            page("users/Index", "app::users::Index", nothing),
            page("users/Index", "app::admins::Index", nothing),
        ];

        assert_eq!(
            render_from(&registered).problems,
            ["`app::users::Index` and `app::admins::Index` are both the page `users/Index`"]
        );
    }

    #[test]
    fn two_components_with_one_typescript_name_are_named() {
        let registered = [
            page("users/index", "app::users::Index", nothing),
            page("users-index", "app::users::List", nothing),
        ];

        assert_eq!(
            render_from(&registered).problems,
            [
                "`app::users::List` and `app::users::Index` share the TypeScript name `UsersIndex`: give one page another component"
            ]
        );
    }

    #[test]
    fn a_page_and_a_type_with_one_name_are_named() {
        let registered = [page("users/Index", "app::users::Index", same_index)];

        assert_eq!(
            render_from(&registered).problems,
            [format!(
                "`app::users::Index` and `{}` share the TypeScript name `UsersIndex`: rename the type with `#[ts(rename = \"..\")]`",
                type_name::<UsersIndex>()
            )]
        );
    }

    mod pagination {
        /// A type named like what the file declares itself.
        #[derive(serde::Serialize, ts_rs::TS)]
        pub(super) struct PageProps {
            pub(super) current: u32,
        }
    }

    fn reserved_type(fields: &mut Fields<'_>) {
        fields.add::<pagination::PageProps>("pages", "");
    }

    #[test]
    fn a_type_may_not_have_a_name_the_file_needs_for_itself() {
        let registered = [page("users/Index", "app::users::Index", reserved_type)];

        assert_eq!(
            render_from(&registered).problems,
            [format!(
                "`{}` has the TypeScript name `PageProps`, which the generated file needs for itself: rename the type with \
                 `#[ts(rename = \"..\")]`",
                type_name::<pagination::PageProps>()
            )]
        );
    }

    #[test]
    fn a_page_may_not_have_a_name_the_file_needs_for_itself() {
        let registered = [
            page("page-props", "app::PageProps", nothing),
            page("shared/data", "app::SharedData", nothing),
        ];

        assert_eq!(
            render_from(&registered).problems,
            [
                "`app::PageProps` would be named `PageProps`, which the generated file needs for itself: give the page another component",
                "`app::SharedData` would be named `SharedData`, which the generated file needs for itself: give the page another component",
            ]
        );
    }

    #[test]
    fn an_application_shares_one_set_of_props() {
        let registered = [
            Registered::shared("app::Shared", "", nothing),
            Registered::shared("app::MoreShared", "", nothing),
        ];

        let types = render_from(&registered);
        assert_eq!(
            types.problems,
            ["`app::Shared` and `app::MoreShared` both derive `SharedProps`: an application shares one set of props"]
        );
        assert_eq!(types.components, [], "shared props are no page");
    }

    #[test]
    fn a_component_names_its_type() {
        assert_eq!(type_name_of("users/Index"), "UsersIndex");
        assert_eq!(type_name_of("super-admin/theme"), "SuperAdminTheme");
        assert_eq!(type_name_of("Dashboard"), "Dashboard");
        assert_eq!(type_name_of("2fa/Setup"), "Page2faSetup");
    }

    #[test]
    fn a_doc_comment_has_a_line_for_each_line_of_text() {
        assert_eq!(doc_comment("", "    "), "");
        assert_eq!(doc_comment("One line.", ""), "/** One line. */\n");
        assert_eq!(
            doc_comment("First.\n\nEnds */ here.", "    "),
            "    /**\n     * First.\n     *\n     * Ends *\\/ here.\n     */\n"
        );
    }
}
