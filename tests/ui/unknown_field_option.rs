use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
struct Index {
    #[page(skip)]
    name: String,
}

fn main() {}
