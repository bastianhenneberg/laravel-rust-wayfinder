//! Typed TypeScript functions for the routes and Inertia page props of Laravel for Rust applications, in the style of
//! Laravel Wayfinder: `wayfinder:generate` writes a function for each handler, so `update(user.id)` becomes
//! `{ url: '/users/42', method: 'put' }`, and a type for the props of each page that `#[derive(Page)]` describes.
//!
//! This is a community package. It is not made, maintained or endorsed by Laravel.
//!
//! Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
//! [CHANGELOG] with the steps to upgrade. Security fixes go to the latest minor version: report a vulnerability
//! privately as described in [SECURITY.md].
//!
//! [CHANGELOG]: https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/CHANGELOG.md
//! [SECURITY.md]: https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/SECURITY.md
//!
//! The sections below set the package up step by step and then say what it generates, in detail.
//!
#![doc = include_str!("../docs/guide.md")]
#![warn(
    missing_docs,
    missing_debug_implementations,
    clippy::clone_on_ref_ptr,
    clippy::missing_errors_doc,
    clippy::must_use_candidate
)]

mod command;
mod files;
mod framework_types;
mod page;
mod page_modules;
mod page_types;
mod provider;
mod routes;
mod typescript;

pub use page::{Deferred, Page, SharedProps, typescript};
pub use provider::WayfinderServiceProvider;

/// What the derive macros expand to. Not public API: it may change in any release.
#[doc(hidden)]
pub mod __private {
    pub use inventory;
    pub use laravel::inertia::{Page as InertiaPage, Props, render};

    pub use crate::framework_types::{TextInTypeScript, is_text_in_typescript};

    pub use crate::page_types::{Fields, Registered};
}

/// `count` of `noun`, in the plural unless there is one: `1 route`, `2 routes`.
fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

#[doc = include_str!("../docs/readme-examples.md")]
#[cfg(doctest)]
struct ReadmeExamples;

#[cfg(test)]
mod tests {
    #[test]
    fn one_is_counted_in_the_singular() {
        assert_eq!(super::counted(1, "route"), "1 route");
        assert_eq!(super::counted(2, "file"), "2 files");
        assert_eq!(super::counted(0, "file"), "0 files");
    }
}
