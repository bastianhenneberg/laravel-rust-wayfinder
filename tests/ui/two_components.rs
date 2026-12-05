use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
#[page("users/List")]
struct Index;

fn main() {}
