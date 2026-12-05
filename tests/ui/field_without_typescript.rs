use laravel_rust_wayfinder::Page;
use serde::Serialize;

#[derive(Serialize)]
struct Listed {
    name: String,
}

#[derive(Page)]
#[page("users/Index")]
struct Index {
    users: Vec<Listed>,
}

fn main() {}
