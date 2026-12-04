# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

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
