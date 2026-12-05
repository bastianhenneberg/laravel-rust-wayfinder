use laravel_rust_wayfinder::Page;
use ts_rs::TS;

#[derive(TS)]
struct Listed {
    name: String,
}

#[derive(Page)]
#[page("users/Index")]
struct Index {
    users: Vec<Listed>,
}

fn main() {}
