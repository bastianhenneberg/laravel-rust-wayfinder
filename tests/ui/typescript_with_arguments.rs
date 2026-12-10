use laravel_rust_wayfinder::typescript;
use serde::Serialize;

#[typescript(export)]
#[derive(Serialize)]
struct Listed {
    name: String,
}

fn main() {}
