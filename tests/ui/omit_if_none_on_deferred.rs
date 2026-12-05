use laravel_rust_wayfinder::{Deferred, Page};

#[derive(Page)]
#[page("Dashboard")]
struct Dashboard {
    #[page(omit_if_none)]
    visits: Deferred<u64>,
}

fn main() {}
