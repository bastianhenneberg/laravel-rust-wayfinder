use laravel_rust_wayfinder::Page;

#[derive(Page)]
#[page("users/Index")]
enum Index {
    Empty,
}

fn main() {}
