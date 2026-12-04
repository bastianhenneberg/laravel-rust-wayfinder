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
mod provider;
mod routes;
mod typescript;

pub use provider::WayfinderServiceProvider;
