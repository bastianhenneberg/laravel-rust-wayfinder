use laravel_rust_wayfinder::typescript;
use serde::Serialize;

type When = laravel::time::Timestamp;

#[typescript]
#[derive(Serialize)]
struct Listed {
    created_at: When,
}

fn main() {}
