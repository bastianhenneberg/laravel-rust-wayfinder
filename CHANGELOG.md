# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

## 0.1.1 – 2026-12-05

### Fixed

- A handler with a Unicode name, such as `grüße::sag_über`, gets its action (`sagÜber`) instead of being
  left out without a word as a route without a handler. Every Rust identifier is a TypeScript one too, so
  a handler path is told apart by Unicode's XID, as Rust's identifiers are, including combining marks, a
  virama or a middle dot.
  Applications without such handlers get the same files as before. File names are compared in NFC, the
  form Rust writes identifiers in, so a file system that lists them decomposed, as macOS's HFS+ does,
  doesn't make a current file look stale.
- A failed write no longer leaves its temporary file behind, which stopped every later run until it was
  deleted by hand. Each file is now written under a new random name next to it and renamed into place;
  if writing fails, that file is removed again.
- A temporary file a run killed while writing left behind is named by the next run, so you can delete
  it.
- A generated file the command can't read is reported as such, instead of as a file of your own or, with
  `--check`, as out of date.

### Changed

- Inside: a handler is parsed into its module and function once, and warnings, left-out routes and methods
  are types rather than text. The messages are the same.
- New dependencies: `tempfile`, `icu_normalizer` and `unicode-ident`, which `laravel-rust` already depends on.

## 0.1.0 – 2026-12-04

First release. The generator and its TypeScript runtime are adapted from the Wayfinder draft for Laravel
for Rust ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT), which was
closed without being merged. They grew inside an application before moving here.

### Added

- `WayfinderServiceProvider`, which adds the `wayfinder:generate` command, with `except` to leave out
  modules or handlers. The framework's own handlers and those of `laravel-rust-devtools` are left out.
- `wayfinder:generate` writes `resources/js/actions/…`, one module per handler module, and the runtime in
  `resources/js/wayfinder/index.ts`. `--path` writes elsewhere, `--check` fails when a file is out of date.
- Actions return `{ url, method }` and offer `.url()`, a function per method, `.form()` with `_method`,
  `query` and `mergeQuery`, as in the draft.

### Changed, compared with the draft

- Reads only the framework's public route table (`Application::routes`), so it works with the released
  `laravel-rust` 0.2 rather than a changed framework.
- Understands `{post:slug}`, which `laravel-rust` 0.2 added.
- Encodes `.` and `..` parameters as `%2E`, so a link can't leave its route, treats an empty required
  parameter as missing, and refuses a value more than the route has placeholders, all as the framework's
  `route!` does.
- Never replaces a file of yours: a file without the header where a generated file or its temporary
  file goes, or a symbolic link on the way to one, stops the command before it writes anything.
  Directories of your own stay.
- Warns about an entry in `except` that matches no handler.
- Drops `_method` from every query, as the framework reads it from the query string too; only `form`
  adds it.
- No page types: the draft's typed Inertia props needed changes to the framework.
