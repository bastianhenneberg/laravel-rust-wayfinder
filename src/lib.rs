#![doc = include_str!("../README.md")]
#![warn(
    missing_docs,
    missing_debug_implementations,
    clippy::clone_on_ref_ptr,
    clippy::missing_errors_doc,
    clippy::must_use_candidate
)]

mod command;
mod files;
mod page;
mod page_types;
mod provider;
mod routes;
mod typescript;

pub use laravel_rust_wayfinder_macros::{Page, SharedProps};
pub use page::{Deferred, Page, SharedProps};
pub use provider::WayfinderServiceProvider;

/// What the derive macros expand to. Not public API: it may change in any release.
#[doc(hidden)]
pub mod __private {
    pub use inventory;
    pub use laravel::inertia::Props;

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

#[cfg(test)]
mod tests {
    #[test]
    fn one_is_counted_in_the_singular() {
        assert_eq!(super::counted(1, "route"), "1 route");
        assert_eq!(super::counted(2, "file"), "2 files");
        assert_eq!(super::counted(0, "file"), "0 files");
    }
}
