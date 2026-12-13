//! The macros of [`laravel-rust-wayfinder`](https://crates.io/crates/laravel-rust-wayfinder).
//! Use them through that crate, as `laravel_rust_wayfinder::Page`,
//! `laravel_rust_wayfinder::SharedProps` and `laravel_rust_wayfinder::typescript`; their
//! documentation is there.
#![warn(missing_docs)]

mod framework_types;

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned as _;
use syn::{Attribute, Data, DeriveInput, Expr, ExprLit, Fields, GenericArgument, Lit, LitStr, PathArguments, Type};

use crate::framework_types::{as_text, is_described_by_hand};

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

/// A type the props use, described to TypeScript: `#[typescript]` in place of `#[derive(ts_rs::TS)]`.
#[proc_macro_attribute]
pub fn typescript(arguments: TokenStream, item: TokenStream) -> TokenStream {
    typescript_item(&arguments.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn typescript_item(arguments: &TokenStream2, item: TokenStream2) -> syn::Result<TokenStream2> {
    if !arguments.is_empty() {
        return Err(syn::Error::new(
            arguments.span(),
            "`#[typescript]` takes no arguments: say the rest with `#[ts(..)]`",
        ));
    }
    let mut input: DeriveInput = syn::parse2(item)?;
    if let Some(derive) = input.attrs.iter().find(|attr| derives_ts(attr)) {
        return Err(syn::Error::new(
            derive.span(),
            "`#[typescript]` derives `TS` itself: take `TS` out of this `#[derive(..)]`",
        ));
    }
    let fields: Vec<&mut syn::Field> = match &mut input.data {
        Data::Struct(data) => data.fields.iter_mut().collect(),
        Data::Enum(data) => data
            .variants
            .iter_mut()
            .flat_map(|variant| variant.fields.iter_mut())
            .collect(),
        Data::Union(data) => {
            return Err(syn::Error::new(
                data.union_token.span,
                "ts-rs describes structs and enums, not unions",
            ));
        }
    };
    let mut checks = TokenStream2::new();
    for field in fields {
        if is_described_by_hand(&field.attrs) {
            continue;
        }
        if let Some(text) = as_text(&field.ty) {
            let ty = text.ty;
            let ty = quote!(#ty).to_string();
            field.attrs.push(syn::parse_quote!(#[ts(as = #ty)]));
            checks.extend(text.checks);
        }
    }
    Ok(quote! {
        #[derive(::ts_rs::TS)]
        #input
        #checks
    })
}

/// `#[derive(.., TS)]`, which would derive `TS` a second time.
fn derives_ts(attr: &Attribute) -> bool {
    attr.path().is_ident("derive")
        && attr
            .parse_args_with(syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
            .is_ok_and(|paths| {
                paths
                    .iter()
                    .any(|path| path.segments.last().is_some_and(|last| last.ident == "TS"))
            })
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
    /// Where an error about the field's type points.
    span: Span,
    name: String,
    /// The type the page receives once the prop is there.
    ty: Type,
    sent: Sent,
    docs: String,
}

fn expand(input: TokenStream2, kind: Kind) -> syn::Result<TokenStream2> {
    let input: DeriveInput = syn::parse2(input)?;
    let fields = fields_of(&input)?;
    let component = component(&input.attrs, kind)?;

    let ident = &input.ident;
    let vis = &input.vis;
    let private = quote!(::laravel_rust_wayfinder::__private);
    let into_props = into_props(vis, &fields);
    let described = fields.iter().map(|field| {
        let (name, ty, docs) = (&field.name, &field.ty, &field.docs);
        match field.sent {
            Sent::Always => quote_spanned! {field.span=> fields.add::<#ty>(#name, #docs); },
            Sent::WhenSome | Sent::Deferred => quote_spanned! {field.span=> fields.add_optional::<#ty>(#name, #docs); },
        }
    });
    let docs = docs(&input.attrs);
    let rust_name = quote!(::core::concat!(
        ::core::module_path!(),
        "::",
        ::core::stringify!(#ident)
    ));

    let (methods, registered) = match kind {
        Kind::Page => {
            let Some(component) = component else {
                return Err(syn::Error::new(
                    input.ident.span(),
                    "name the page's component: `#[page(\"users/Index\")]`",
                ));
            };
            (
                quote! {
                    /// The page's component, as Inertia resolves it.
                    #vis const COMPONENT: &'static str = #component;

                    #into_props

                    /// Render the page with these props.
                    #[must_use]
                    #vis fn render(self) -> #private::InertiaPage {
                        #private::render(Self::COMPONENT, self.into_props())
                    }
                },
                quote!(#private::Registered::page(#component, #rust_name, #docs, describe)),
            )
        }
        Kind::Shared => (
            into_props,
            quote!(#private::Registered::shared(#rust_name, #docs, describe)),
        ),
    };

    Ok(quote! {
        impl #ident {
            #methods
        }

        const _: () = {
            fn describe(fields: &mut #private::Fields<'_>) {
                #(#described)*
            }

            #private::inventory::submit! { #registered }
        };
    })
}

/// The props of a struct with named fields, none of a unit struct; anything else has no props TypeScript can name.
fn fields_of(input: &DeriveInput) -> syn::Result<Vec<Field>> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(
            input.generics.span(),
            "page props can't be generic: TypeScript needs one type per page",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new(
            input.ident.span(),
            "page props must be a struct with named fields, or a unit struct for a page without props",
        ));
    };
    match &data.fields {
        Fields::Named(named) => named.named.iter().map(field).collect(),
        Fields::Unit => Ok(Vec::new()),
        Fields::Unnamed(_) => Err(syn::Error::new(
            data.fields.span(),
            "page props must be a struct with named fields, or a unit struct for a page without props",
        )),
    }
}

/// `into_props()`, which puts each field in the props as the page receives it.
fn into_props(vis: &syn::Visibility, fields: &[Field]) -> TokenStream2 {
    let private = quote!(::laravel_rust_wayfinder::__private);
    let inserts = fields.iter().map(|field| {
        let (ident, name) = (&field.ident, &field.name);
        match field.sent {
            Sent::WhenSome => quote_spanned! {field.span=>
                if let ::core::option::Option::Some(value) = self.#ident {
                    props.insert(#name, value);
                }
            },
            Sent::Always | Sent::Deferred => quote_spanned! {field.span=> props.insert(#name, self.#ident); },
        }
    });
    let new_props = if fields.is_empty() {
        quote!(let props = #private::Props::new();)
    } else {
        quote!(let mut props = #private::Props::new();)
    };

    quote! {
        /// The props, as the page receives them.
        #[must_use]
        #vis fn into_props(self) -> #private::Props {
            #new_props
            #(#inserts)*
            props
        }
    }
}

/// The component of `#[page("users/Index")]`, which a page needs and shared props don't have.
fn component(attrs: &[Attribute], kind: Kind) -> syn::Result<Option<LitStr>> {
    let mut found = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("page")) {
        if matches!(kind, Kind::Shared) {
            return Err(syn::Error::new(
                attr.path().span(),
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
            return Err(syn::Error::new(attr.path().span(), "a page has one component"));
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
        span: field.ty.span(),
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
