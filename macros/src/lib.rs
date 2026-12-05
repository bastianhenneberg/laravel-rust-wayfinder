//! The derive macros of [`laravel-rust-wayfinder`](https://crates.io/crates/laravel-rust-wayfinder).
//! Use them through that crate, as `laravel_rust_wayfinder::Page` and
//! `laravel_rust_wayfinder::SharedProps`; their documentation is there.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::spanned::Spanned as _;
use syn::{Attribute, Data, DeriveInput, Expr, ExprLit, Fields, GenericArgument, Lit, LitStr, PathArguments, Type};

/// The props of an Inertia page: `#[derive(Page)]` with `#[page("users/Index")]`.
#[proc_macro_derive(Page, attributes(page))]
pub fn derive_page(input: TokenStream) -> TokenStream {
    expand(input.into(), Kind::Page)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The props every page shares: `#[derive(SharedProps)]`.
#[proc_macro_derive(SharedProps, attributes(page))]
pub fn derive_shared_props(input: TokenStream) -> TokenStream {
    expand(input.into(), Kind::Shared)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[derive(Clone, Copy)]
enum Kind {
    Page,
    Shared,
}

/// How a field reaches the page.
enum Sent {
    /// Always, as it is.
    Always,
    /// Only when it is `Some`, so the page sees it as optional.
    WhenSome,
    /// After the first render, so the page sees it as optional.
    Deferred,
}

struct Field {
    ident: syn::Ident,
    name: String,
    /// The type the page receives once the prop is there.
    ty: Type,
    sent: Sent,
    docs: String,
}

fn expand(input: TokenStream2, kind: Kind) -> syn::Result<TokenStream2> {
    let input: DeriveInput = syn::parse2(input)?;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(
            input.generics.span(),
            "page props can't be generic: TypeScript needs one type per page",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new(
            Span::call_site(),
            "page props must be a struct with named fields",
        ));
    };
    let Fields::Named(named) = &data.fields else {
        return Err(syn::Error::new(
            data.fields.span(),
            "page props must be a struct with named fields",
        ));
    };
    let component = component(&input.attrs, kind)?;
    let fields = named.named.iter().map(field).collect::<syn::Result<Vec<_>>>()?;

    let ident = &input.ident;
    let private = quote!(::laravel_rust_wayfinder::__private);
    let inserts = fields.iter().map(|field| {
        let (ident, name) = (&field.ident, &field.name);
        match field.sent {
            Sent::WhenSome => quote! {
                if let ::core::option::Option::Some(value) = self.#ident {
                    props.insert(#name, value);
                }
            },
            Sent::Always | Sent::Deferred => quote! { props.insert(#name, self.#ident); },
        }
    });
    let described = fields.iter().map(|field| {
        let (name, ty, docs) = (&field.name, &field.ty, &field.docs);
        match field.sent {
            Sent::Always => quote! { fields.add::<#ty>(#name, #docs); },
            Sent::WhenSome | Sent::Deferred => quote! { fields.add_optional::<#ty>(#name, #docs); },
        }
    });
    let docs = docs(&input.attrs);
    let rust_name = quote!(::core::concat!(
        ::core::module_path!(),
        "::",
        ::core::stringify!(#ident)
    ));

    let into_props = quote! {
        fn into_props(self) -> #private::Props {
            let mut props = #private::Props::new();
            #(#inserts)*
            props
        }
    };
    let (trait_impl, registered) = match kind {
        Kind::Page => {
            let Some(component) = component else {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "name the page's component: `#[page(\"users/Index\")]`",
                ));
            };
            (
                quote! {
                    impl ::laravel_rust_wayfinder::Page for #ident {
                        const COMPONENT: &'static str = #component;

                        #into_props
                    }
                },
                quote!(#private::Registered::page(#component, #rust_name, #docs, describe)),
            )
        }
        Kind::Shared => (
            quote! {
                impl ::laravel_rust_wayfinder::SharedProps for #ident {
                    #into_props
                }
            },
            quote!(#private::Registered::shared(#rust_name, #docs, describe)),
        ),
    };

    Ok(quote! {
        #trait_impl

        const _: () = {
            fn describe(fields: &mut #private::Fields<'_>) {
                #(#described)*
            }

            #private::inventory::submit! { #registered }
        };
    })
}

/// The component of `#[page("users/Index")]`, which a page needs and shared props don't have.
fn component(attrs: &[Attribute], kind: Kind) -> syn::Result<Option<LitStr>> {
    let mut found = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("page")) {
        if matches!(kind, Kind::Shared) {
            return Err(syn::Error::new(
                attr.span(),
                "shared props belong to every page: leave out `#[page(..)]`",
            ));
        }
        let component: LitStr = attr
            .parse_args()
            .map_err(|error| syn::Error::new(error.span(), "name the page's component: `#[page(\"users/Index\")]`"))?;
        if component.value().trim().is_empty() {
            return Err(syn::Error::new(component.span(), "the component can't be empty"));
        }
        if found.replace(component).is_some() {
            return Err(syn::Error::new(attr.span(), "a page has one component"));
        }
    }
    Ok(found)
}

fn field(field: &syn::Field) -> syn::Result<Field> {
    let Some(ident) = field.ident.clone() else {
        return Err(syn::Error::new(
            field.span(),
            "page props must be a struct with named fields",
        ));
    };
    let mut omit_if_none = false;
    for attr in field.attrs.iter().filter(|attr| attr.path().is_ident("page")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("omit_if_none") {
                omit_if_none = true;
                Ok(())
            } else {
                Err(meta.error("unknown option: a field of page props takes `#[page(omit_if_none)]`"))
            }
        })?;
    }

    let (ty, sent) = if let Some(inner) = only_argument(&field.ty, "Deferred") {
        if omit_if_none {
            return Err(syn::Error::new(
                field.ty.span(),
                "a deferred prop is never sent first, so `omit_if_none` has nothing to leave out",
            ));
        }
        (inner.clone(), Sent::Deferred)
    } else if omit_if_none {
        let Some(inner) = only_argument(&field.ty, "Option") else {
            return Err(syn::Error::new(
                field.ty.span(),
                "`omit_if_none` leaves out a `None`, so the field must be an `Option<..>`",
            ));
        };
        (inner.clone(), Sent::WhenSome)
    } else {
        (field.ty.clone(), Sent::Always)
    };

    let name = ident.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name).to_owned();
    Ok(Field {
        ident,
        name,
        ty,
        sent,
        docs: docs(&field.attrs),
    })
}

/// `T` in `Wrapper<T>` when the type's last segment is named `wrapper`.
fn only_argument<'a>(ty: &'a Type, wrapper: &str) -> Option<&'a Type> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != wrapper {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    match arguments.args.iter().collect::<Vec<_>>().as_slice() {
        [GenericArgument::Type(inner)] => Some(inner),
        _ => None,
    }
}

/// The documentation comment, one line per `///` line, without the space after the slashes.
fn docs(attrs: &[Attribute]) -> String {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| match &attr.meta.require_name_value().ok()?.value {
            Expr::Lit(ExprLit {
                lit: Lit::Str(text), ..
            }) => Some(text.value()),
            _ => None,
        })
        .map(|line| line.strip_prefix(' ').map(str::to_owned).unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(input: TokenStream2, kind: Kind) -> String {
        match expand(input, kind) {
            Ok(expanded) => panic!("expected an error, got {expanded}"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_page_names_its_component() {
        assert_eq!(
            error(
                quote!(
                    struct Index {
                        users: Vec<String>,
                    }
                ),
                Kind::Page
            ),
            "name the page's component: `#[page(\"users/Index\")]`"
        );
        assert_eq!(
            error(
                quote!(
                    #[page(users)]
                    struct Index {}
                ),
                Kind::Page
            ),
            "name the page's component: `#[page(\"users/Index\")]`"
        );
        assert_eq!(
            error(
                quote!(
                    #[page(" ")]
                    struct Index {}
                ),
                Kind::Page
            ),
            "the component can't be empty"
        );
        assert_eq!(
            error(
                quote!(
                    #[page("a")]
                    #[page("b")]
                    struct Index {}
                ),
                Kind::Page
            ),
            "a page has one component"
        );
    }

    #[test]
    fn shared_props_have_no_component() {
        assert_eq!(
            error(
                quote!(
                    #[page("Shared")]
                    struct Shared {}
                ),
                Kind::Shared
            ),
            "shared props belong to every page: leave out `#[page(..)]`"
        );
    }

    #[test]
    fn props_are_a_struct_with_named_fields_and_no_generics() {
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    struct Index(String);
                ),
                Kind::Page
            ),
            "page props must be a struct with named fields"
        );
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    enum Index {
                        A,
                    }
                ),
                Kind::Page
            ),
            "page props must be a struct with named fields"
        );
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    struct Index<T> {
                        items: Vec<T>,
                    }
                ),
                Kind::Page
            ),
            "page props can't be generic: TypeScript needs one type per page"
        );
    }

    #[test]
    fn only_an_option_may_be_omitted_and_never_a_deferred_prop() {
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    struct Index {
                        #[page(omit_if_none)]
                        name: String,
                    }
                ),
                Kind::Page
            ),
            "`omit_if_none` leaves out a `None`, so the field must be an `Option<..>`"
        );
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    struct Index {
                        #[page(omit_if_none)]
                        visits: Deferred<u64>,
                    }
                ),
                Kind::Page
            ),
            "a deferred prop is never sent first, so `omit_if_none` has nothing to leave out"
        );
        assert_eq!(
            error(
                quote!(
                    #[page("Index")]
                    struct Index {
                        #[page(skip)]
                        name: String,
                    }
                ),
                Kind::Page
            ),
            "unknown option: a field of page props takes `#[page(omit_if_none)]`"
        );
    }

    #[test]
    fn a_field_is_described_by_the_type_the_page_receives() {
        let expanded = expand(
            quote! {
                #[page("Index")]
                struct Index {
                    /// Shown first.
                    r#type: String,
                    #[page(omit_if_none)]
                    admins: Option<Vec<String>>,
                    visits: laravel_rust_wayfinder::Deferred<u64>,
                }
            },
            Kind::Page,
        )
        .unwrap()
        .to_string();

        assert!(
            expanded.contains(r#"fields . add :: < String > ("type" , "Shown first.")"#),
            "{expanded}"
        );
        assert!(
            expanded.contains(r#"fields . add_optional :: < Vec < String > > ("admins" , "")"#),
            "{expanded}"
        );
        assert!(
            expanded.contains(r#"fields . add_optional :: < u64 > ("visits" , "")"#),
            "{expanded}"
        );
        assert!(
            expanded.contains(r#"props . insert ("type" , self . r#type)"#),
            "{expanded}"
        );
    }
}
