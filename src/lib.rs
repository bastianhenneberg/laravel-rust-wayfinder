// docs.rs shows the README as the crate's page; its examples compile from docs/readme-examples.md instead, with what
// they need around them.
#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]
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
