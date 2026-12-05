use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
struct Index(String);

fn main() {}
