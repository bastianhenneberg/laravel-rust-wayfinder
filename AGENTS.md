# laravel-rust-wayfinder

An open-source Laravel for Rust package: the `wayfinder:generate` command writes typed TypeScript
functions for an application's routes, the runtime they share, and the props of the Inertia pages that
`#[derive(Page)]` and `#[derive(SharedProps)]` describe. The crate is meant to be read and
reused by others, so it is held to library standards, not application standards.

## Layout

- The crate is the repository root: `src/` (routes → TypeScript → files, and the command), the
  runtime in `resources/js/wayfinder.ts` with its Vitest tests in `resources/js/tests/`, the command's
  tests in `tests/generate.rs` against the generated fixtures in `tests/fixtures/generated/` and the
  URLs of `route!` in `tests/fixtures/route-urls.json`, which the runtime's tests must build alike
  (`WAYFINDER_BLESS=1` rewrites both), inner workings in the modules' own tests.
- Page props: the public API in `src/page.rs`, the generator of `wayfinder/pages.ts` in
  `src/page_types.rs`, the derives' errors in `tests/ui/` (`tests/ui.rs`; their `.stderr` written by
  CI's Rust with `TRYBUILD=overwrite scripts/rust-like-ci.sh`), its tests in `tests/pages.rs` (a test binary of its own, since pages register
  for the whole binary) against `tests/fixtures/generated/wayfinder/pages.ts`, which
  `resources/js/tests/pages.test.ts` type-checks.
- `macros/` is the second crate of the workspace, `laravel-rust-wayfinder-macros`: the two derives.
  It is published with the same version and only used through the main crate.
- `package.json` is tooling only (TypeScript, Vite+): no npm package, the runtime ships in the crate. It and its lock
  name the crate's version, and `tests/versions.rs` fails until a release raises all three.
- `.agents/skills/` — agent skills (see Skills below).

## Commands

- Lint: `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- Test: `cargo test --workspace --all-features --locked`
- Runtime: `npm ci`, `npm run check` (types, format, lint), `npm test` (Vitest)
- Format: `cargo fmt --all`
- Docs: `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`
- Package: `cargo package --workspace --locked` (builds both crates on their own, as crates.io will)
- Dependencies: `cargo deny check`; `scripts/deny-like-ci.sh` runs it as CI does (needs Docker).
- CI's Rust: `scripts/rust-like-ci.sh` runs the Rust job with the Rust CI pins
  (`.github/rust-version`), in Docker; a newer clippy finds more than an older one. Run it on a
  clean checkout: `cargo package` refuses uncommitted changes.
- Oldest framework: CI's `laravel-rust minimum` job lints and tests with the oldest laravel-rust
  `Cargo.toml` allows.

Tests need no database, no `.env` and no server.

## Skills

Load the relevant skill under `.agents/skills/` (Claude Code finds them through `.claude/skills`;
`skills-lock.json` pins the ones installed with `npx skills add`):

- `writing-laravel-rust-apps` — locating the version-matched framework docs
  (`scripts/docs-path.mjs`), structure and Rust style. Never guess a Laravel for Rust API from
  Laravel for PHP.
- `inertia-frontend`, `testing-laravel-rust-apps` — the framework parts this crate plugs into.
- `ai-sdk` — agents, tools and embeddings with `laravel::ai`; this crate uses none of it so far.
- `rust-best-practices` — general Rust: borrowing, errors, clippy, docs.

When skills disagree, the Laravel for Rust skills win for anything the framework covers.

## Rules for the crate

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) and the
  [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/). The public API reads
  like Laravel's: names say the effect, no boolean arguments, every public item documented.
- Lints live in `Cargo.toml` (the Pragmatic Rust Guidelines' set, plus: no `unsafe`, no
  `unwrap`/`expect`/`panic!`/`todo!` outside tests, no `#[allow]`); `lib.rs` adds `missing_docs`.
  Fix a lint rather than silencing it; when silencing is right, use `#[expect(.., reason = "..")]`.
- Errors are `laravel::Result` with context; no panics in library code.
- No Cargo features and no feature flag: the crate adds a console command, and derives that run nothing
  while the application serves requests except building the props a handler renders.
- The generated TypeScript and the runtime stay close to laravel/rust-framework#9 (MIT, see
  `LICENSE`): same import paths, same `{ url, method }` shape. A departure is named in `CHANGELOG.md`.
- Page props translate their types with ts-rs (`ts_rs::TS`); the crate writes only the page types,
  `SharedData` and `PageProps` itself. Keep the derives' API close to laravel/rust-framework#631's
  `#[derive(Wayfinder)]`, so an application can move to the framework's Wayfinder once it types pages.
- Every new dependency is justified (license, maintenance, why the framework doesn't cover it);
  `cargo deny check` stays green.
- No dead code, leftovers or comments that narrate the code; comments only for a non-obvious *why*.
- Semver: anything public (types, functions, the command and its options, the generated files'
  paths and exports, the runtime's exports) changes only
  in a new minor version while the crate is 0.x, with a `CHANGELOG.md` entry that says what an
  application does about it.
