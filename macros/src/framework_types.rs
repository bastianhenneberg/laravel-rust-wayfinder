//! The framework's types that JSON carries as text but ts-rs can't describe: `Timestamp`, which is
//! `jiff` 1 (ts-rs knows `jiff` 0.2), and `Decimal`, a type of the framework's own. A macro sees
//! only their names, so it writes `String` for them and asks the compiler to confirm that each name
//! really is the framework's type.

use proc_macro2::TokenStream;
use quote::quote_spanned;
use syn::spanned::Spanned as _;
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, PathArguments, Type};

const NAMES: [&str; 2] = ["Timestamp", "Decimal"];

/// A field's type with every framework type in it written as `String`.
pub(crate) struct AsText {
    /// The type TypeScript describes.
    pub(crate) ty: Type,
    /// Asks the compiler whether each replaced type is the framework's.
    pub(crate) checks: TokenStream,
}

/// `ty` with the framework's types written as `String`, or `None` when it holds none of them.
pub(crate) fn as_text(ty: &Type) -> Option<AsText> {
    let mut replacer = Replacer::default();
    let mut ty = ty.clone();
    replacer.visit_type_mut(&mut ty);
    (!replacer.replaced.is_empty()).then(|| {
        let checks = replacer.replaced.iter().map(|original| {
            quote_spanned! {original.span()=>
                const _: () = ::laravel_rust_wayfinder::__private::is_text_in_typescript::<#original>();
            }
        });
        AsText {
            ty,
            checks: checks.collect(),
        }
    })
}

/// Whether the field already tells ts-rs or serde how it is written, so it is left as it is.
pub(crate) fn is_described_by_hand(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let keys: &[&str] = if attr.path().is_ident("ts") {
            &["as", "type"]
        } else if attr.path().is_ident("serde") {
            &["with", "serialize_with"]
        } else {
            return false;
        };
        let mut found = false;
        // An attribute this can't read is ts-rs's or serde's to report.
        let _ignored = attr.parse_nested_meta(|meta| {
            found |= keys.iter().any(|key| meta.path.is_ident(key));
            if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<syn::Expr>()?;
            } else if meta.input.peek(syn::token::Paren) {
                meta.input.parse::<proc_macro2::Group>()?;
            }
            Ok(())
        });
        found
    })
}

#[derive(Default)]
struct Replacer {
    replaced: Vec<Type>,
}

impl VisitMut for Replacer {
    #[expect(
        clippy::renamed_function_params,
        reason = "syn calls it `i`, which says nothing here"
    )]
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if is_framework_type(ty) {
            let string = syn::parse_quote_spanned!(ty.span()=> ::std::string::String);
            self.replaced.push(std::mem::replace(ty, string));
        } else {
            visit_mut::visit_type_mut(self, ty);
        }
    }
}

/// A path whose last segment is one of [`NAMES`], without arguments of its own.
fn is_framework_type(ty: &Type) -> bool {
    let Type::Path(path) = ty else { return false };
    path.qself.is_none()
        && path.path.segments.last().is_some_and(|last| {
            matches!(last.arguments, PathArguments::None) && NAMES.iter().any(|name| last.ident == name)
        })
}

#[cfg(test)]
mod tests {
    use quote::ToTokens as _;
    use syn::parse_quote;

    use super::*;

    fn text(ty: &Type) -> Option<String> {
        as_text(ty).map(|as_text| as_text.ty.into_token_stream().to_string().replace(' ', ""))
    }

    #[test]
    fn the_framework_types_are_text_wherever_they_sit() {
        assert_eq!(text(&parse_quote!(Timestamp)).as_deref(), Some("::std::string::String"));
        assert_eq!(
            text(&parse_quote!(Option<laravel::time::Timestamp>)).as_deref(),
            Some("Option<::std::string::String>")
        );
        assert_eq!(
            text(&parse_quote!(BTreeMap<String, Vec<Decimal>>)).as_deref(),
            Some("BTreeMap<String,Vec<::std::string::String>>")
        );
        assert_eq!(
            text(&parse_quote!((Timestamp, [Decimal; 2]))).as_deref(),
            Some("(::std::string::String,[::std::string::String;2])")
        );
    }

    #[test]
    fn other_types_stay_as_they_are() {
        for ty in [
            parse_quote!(String),
            parse_quote!(Option<Vec<i64>>),
            parse_quote!(Timestamp<Utc>),
            parse_quote!(<T as Trait>::Timestamp),
            parse_quote!(TimestampRange),
        ] {
            assert!(text(&ty).is_none());
        }
    }

    #[test]
    fn each_replaced_type_is_checked_where_it_was_written() {
        let checks = as_text(&parse_quote!(Option<(Timestamp, laravel::numeric::Decimal)>))
            .unwrap()
            .checks
            .to_string();
        assert!(checks.contains("is_text_in_typescript :: < Timestamp >"), "{checks}");
        assert!(
            checks.contains("is_text_in_typescript :: < laravel :: numeric :: Decimal >"),
            "{checks}"
        );
    }

    #[test]
    fn a_field_described_by_hand_is_left_alone() {
        let described: [Attribute; 4] = [
            parse_quote!(#[ts(as = "String")]),
            parse_quote!(#[ts(optional, type = "string")]),
            parse_quote!(#[serde(with = "jiff::fmt::serde::timestamp::second::required")]),
            parse_quote!(#[serde(rename = "at", serialize_with = "seconds")]),
        ];
        for attr in described {
            assert!(is_described_by_hand(&[attr]));
        }
        let plain: [Attribute; 3] = [
            parse_quote!(#[ts(optional)]),
            parse_quote!(#[serde(rename(serialize = "at"))]),
            parse_quote!(#[doc = "When."]),
        ];
        assert!(!is_described_by_hand(&plain));
    }
}
