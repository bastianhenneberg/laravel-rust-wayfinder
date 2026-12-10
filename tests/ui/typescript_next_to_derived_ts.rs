use laravel_rust_wayfinder::typescript;
use serde::Serialize;
use ts_rs::TS;

#[typescript]
#[derive(Serialize, TS)]
struct Listed {
    name: String,
}

fn main() {}
