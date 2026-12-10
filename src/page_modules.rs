//! `wayfinder/page-modules.ts`: a loader for each page component the application renders, for
//! Inertia's `resolve`, so the bundle holds the pages of this build and no others.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::page_types::PAGE_EXTENSIONS;
use crate::typescript::{HEADER, quote};

/// Where the loaders go, relative to the output directory.
pub(crate) const FILE: &str = "wayfinder/page-modules.ts";

/// The application's choice: whether to write [`FILE`], and the components it renders without a
/// `#[derive(Page)]`, such as its error page.
#[derive(Debug, Clone, Default)]
pub(crate) struct PageModules {
    pub(crate) enabled: bool,
    pub(crate) without_props: Vec<String>,
}

/// The contents of [`FILE`] for `components`, each loaded from the file `pages` has for it. A
/// component without a file is left out: the command refuses to write before that.
pub(crate) fn render<'a>(pages: &Path, components: impl IntoIterator<Item = &'a str>) -> String {
    let components: BTreeSet<&str> = components.into_iter().collect();
    let mut file = format!(
        "{HEADER}\n// The page components this build renders, each loaded on its first visit. Inertia's `resolve` reads them\n\
         // here, so a page no handler of this build renders is not bundled.\n\nexport const pageModules = {{\n"
    );
    for component in components {
        if let Some(module) = module_of(pages, component) {
            let _ = writeln!(file, "    {}: () => import({}),", quote(component), quote(&module));
        }
    }
    file.push_str("} satisfies Record<string, () => Promise<unknown>>;\n");
    file
}

/// The module that `wayfinder/page-modules.ts` imports for `component`: without its extension, as
/// the bundler resolves TypeScript and JavaScript, and with it for a single-file component.
fn module_of(pages: &Path, component: &str) -> Option<String> {
    let extension = PAGE_EXTENSIONS
        .iter()
        .find(|extension| pages.join(format!("{component}.{extension}")).is_file())?;

    Some(match *extension {
        "vue" | "svelte" => format!("../pages/{component}.{extension}"),
        _ => format!("../pages/{component}"),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn pages_with(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        dir
    }

    #[test]
    fn each_component_is_loaded_from_its_file_in_order() {
        let pages = pages_with(&["users/Index.tsx", "Error.tsx", "Welcome.vue"]);

        assert_eq!(
            render(pages.path(), ["users/Index", "Welcome", "Error"]),
            format!(
                "{HEADER}\n// The page components this build renders, each loaded on its first visit. Inertia's `resolve` \
                 reads them\n// here, so a page no handler of this build renders is not bundled.\n\n\
                 export const pageModules = {{\n\
                 \x20   'Error': () => import('../pages/Error'),\n\
                 \x20   'Welcome': () => import('../pages/Welcome.vue'),\n\
                 \x20   'users/Index': () => import('../pages/users/Index'),\n\
                 }} satisfies Record<string, () => Promise<unknown>>;\n"
            )
        );
    }

    #[test]
    fn a_component_named_twice_is_loaded_once() {
        let pages = pages_with(&["Error.tsx"]);

        assert_eq!(render(pages.path(), ["Error", "Error"]).matches("'Error'").count(), 1);
    }
}
