//! A `Timestamp` behind an alias. `#[typescript]` sees only the alias's name, so the field stays
//! ts-rs's, which refuses it. rustc reports that once or twice, varying from one run to the next,
//! so unlike `tests/ui` this case is checked for its error, not compared with rustc's whole output.

use std::fs;
use std::path::Path;
use std::process::Command;

const CASE: &str = r"
use laravel_rust_wayfinder::typescript;
use serde::Serialize;

type When = laravel::time::Timestamp;

#[typescript]
#[derive(Serialize)]
pub struct Listed {
    created_at: When,
}
";

#[test]
fn ts_rs_refuses_a_timestamp_behind_an_alias() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let case_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("timestamp-alias");
    fs::create_dir_all(case_dir.join("src")).unwrap();
    fs::write(
        case_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "timestamp-alias"
edition = "2024"
publish = false

[dependencies]
laravel-rust-wayfinder = {{ path = {crate_dir:?} }}
laravel-rust = {{ version = "*", default-features = false, features = ["inertia"] }}
serde = {{ version = "1", features = ["derive"] }}
ts-rs = "12"

[workspace]
"#
        ),
    )
    .unwrap();
    // The lock says which laravel-rust it is: this package's.
    fs::copy(crate_dir.join("Cargo.lock"), case_dir.join("Cargo.lock")).unwrap();
    fs::write(case_dir.join("src/lib.rs"), CASE).unwrap();

    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--quiet", "--message-format", "short"])
        .current_dir(&case_dir)
        .env("CARGO_TARGET_DIR", case_dir.join("target"))
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success(), "the case compiled:\n{errors}");
    assert!(
        errors
            .lines()
            .any(|line| line.contains("error[E0277]") && line.contains("`Timestamp: TS`")),
        "the case failed for another reason:\n{errors}"
    );
}
