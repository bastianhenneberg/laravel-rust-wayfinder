use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page(users::Index)]
struct Index {
    name: String,
}

fn main() {}
