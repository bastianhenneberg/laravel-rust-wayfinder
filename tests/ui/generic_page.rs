use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
struct Index<T> {
    items: Vec<T>,
}

fn main() {}
