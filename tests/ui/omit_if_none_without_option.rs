use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
struct Index {
    #[page(omit_if_none)]
    name: String,
}

fn main() {}
