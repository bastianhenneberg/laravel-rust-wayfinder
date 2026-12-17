//! The tooling's `package.json` and its lock name the crate's version, so a release raises them together.

use std::path::Path;

use serde_json::Value;

/// The JSON file at `path`, relative to the crate.
fn json(path: &str) -> Value {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn the_tooling_names_the_crates_version() {
    let lock = json("package-lock.json");

    assert_eq!(json("package.json")["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(lock["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(lock["packages"][""]["version"], env!("CARGO_PKG_VERSION"));
}
