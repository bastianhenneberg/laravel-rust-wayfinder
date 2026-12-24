# Laravel Rust Wayfinder

Typed TypeScript functions for the routes and Inertia page props of
[Laravel for Rust](https://github.com/laravel/rust-framework) applications, in the style of
[Laravel Wayfinder](https://github.com/laravel/wayfinder).

This is a community package. It is not made, maintained or endorsed by Laravel.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-wayfinder.svg)](https://crates.io/crates/laravel-rust-wayfinder)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-wayfinder)](https://docs.rs/laravel-rust-wayfinder)
[![CI](https://github.com/bastianhenneberg/laravel-rust-wayfinder/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-wayfinder/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-wayfinder.svg)](LICENSE)

[Deutsch](README.de.md)

- **Typed links.** `update(user.id)` is `{ url: '/users/42', method: 'put' }`; `show()` without a user is a type
  error.
- **Typed page props.** A page's props are a struct with `#[derive(Page)]`: the compiler checks the handler, `tsc`
  checks the page.
- **Small bundles.** Every handler is its own export, so a page bundles only the routes it imports.
- **Encoded like the framework.** Parameters are percent-encoded as `route!` encodes them.
- **Nothing extra per request.** The package adds one console command; its derives only build the props a handler
  renders.

## Quick start

Laravel for Rust 0.5 · Rust 1.99. You need TypeScript in the frontend, and `ts-rs` 12 for page props; no npm package.

```sh
cargo add laravel-rust-wayfinder
```

```rust
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(WayfinderServiceProvider::new());
    });
```

```sh
laravel wayfinder:generate          # writes resources/js/actions and resources/js/wayfinder; commit them
laravel wayfinder:generate --check  # in CI: fails when they are out of date
```

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

The [guide on docs.rs](https://docs.rs/laravel-rust-wayfinder) covers parameters, query strings, forms, page props,
shared props and the pages of a build with Cargo features.

## If Laravel for Rust ships its own

Laravel for Rust has an open pull request for a Wayfinder of its own:
[laravel/rust-framework#631](https://github.com/laravel/rust-framework/pull/631), not merged. Until a release has it,
this package is an alternative. The draft may still change; as it stands, moving over looks like this:

- **Remove this package's provider in the same step.** The draft's command is also called `wayfinder:generate`, and
  the framework lets a command registered later replace one of the same name without a warning.
- **Delete the files this package generated**, `resources/js/actions` and its files in `resources/js/wayfinder`. The
  draft writes to `resources/js/wayfinder` too, on every start of its `serve` as well, and replaces only files that
  begin with its own comment: at this package's `index.ts` its `wayfinder:generate` stops with an error, and the other
  files would stay behind unnoticed.
- **Change the imports.** The draft writes the functions to `@/wayfinder/http/handlers/…` instead of
  `@/actions/app/http/handlers/…`. The functions keep the same `{ url, method }` shape.
- **Change the page structs and their pages.** The draft types page props and shared props with derives of its own.
  The struct per page stays, but a handler hands it to `inertia::render` with the component's name, and the page
  imports its type from the handler's file instead of `PageProps` from `@/wayfinder/pages`. The struct of the shared
  props gets `#[wayfinder(shared)]`, and the middleware's `share` returns it with `into_props()`.
- **Replace ts-rs.** The types the props use derive the draft's `Wayfinder` instead of `ts_rs::TS`. For a type of
  another crate that has only `TS`, such as one behind the `typescript` feature of laravel-rust-api-tokens,
  laravel-rust-permissions or laravel-rust-mcp-access, that crate has to follow first.
- **Add `from` to `mergeQuery`.** The draft's takes the URL to read from. Calls with parameters stay: the draft's
  functions take a value, `show(post.slug)`, an array or an object, as this package's do, and the model itself,
  `show(post)`, besides.

This package's CHANGELOG will say when the framework's version is released and what is left to do.

## Status

Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
[CHANGELOG](CHANGELOG.md) with the steps to upgrade. Security fixes go to the latest minor version: report a
vulnerability privately as described in [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE). The generator and its TypeScript runtime are adapted from an earlier Wayfinder draft for
Laravel for Rust ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT).
