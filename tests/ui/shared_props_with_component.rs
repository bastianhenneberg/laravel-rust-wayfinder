use laravel_rust_wayfinder::SharedProps;

#[derive(SharedProps)]
#[page("Shared")]
struct Shared {
    name: String,
}

fn main() {}
