//! The framework's types that `#[typescript]` writes as `String`, since ts-rs
//! can't describe them: `Timestamp` is `jiff` 1, which ts-rs doesn't know, and `Decimal` is the
//! framework's own. Both are sent as text.

/// A framework type that JSON carries as text.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is named like a framework type that TypeScript sees as text, but isn't one",
    label = "not `laravel::time::Timestamp` or `laravel::numeric::Decimal`",
    note = "describe it yourself with `#[ts(as = \"..\")]` or `#[ts(type = \"..\")]` on the field, or put it in a type of your own"
)]
pub trait TextInTypeScript {}

impl TextInTypeScript for laravel::time::Timestamp {}
impl TextInTypeScript for laravel::numeric::Decimal {}

/// Compiles only for a [`TextInTypeScript`] type.
pub const fn is_text_in_typescript<T: TextInTypeScript + ?Sized>() {}
