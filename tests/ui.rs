//! The derives' errors, as a developer sees them. The expected output in `tests/ui/*.stderr` is
//! written by the Rust of `.github/rust-version`; another Rust may word it differently. After an
//! intended change, rewrite it with `TRYBUILD=overwrite scripts/rust-like-ci.sh`.

#[test]
fn misused_derives_explain_themselves() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
