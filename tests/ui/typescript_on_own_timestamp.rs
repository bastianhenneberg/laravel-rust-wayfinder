use laravel_rust_wayfinder::typescript;
use serde::Serialize;

#[derive(Serialize)]
struct Timestamp(u64);

#[typescript]
#[derive(Serialize)]
struct Listed {
    created_at: Option<Timestamp>,
}

fn main() {}
