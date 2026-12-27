# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

## 0.6.0 – 2026-12-27

The package runs on `laravel-rust` 0.7. The derives, the command and the TypeScript it writes stay the same, except for
the names below. `laravel-rust-wayfinder-macros` doesn't depend on the framework and stays at 0.2.3.

### Upgrading

This release requires laravel-rust 0.7. Upgrade the application to laravel-rust 0.7 first, as its `docs/upgrade.md`
describes, and raise this dependency to `0.6` in the same step: an application on laravel-rust 0.7 can't use a package
built for 0.5.

- **A few route parameters have another name.** Since 0.6 the framework makes the singular of a `resource` route by new
  rules, and the generated functions name their parameters after the route: `caches` had `{cach}` and has `{cache}`,
  `media` had `{media}` and has `{medium}`, `data` had `{datum}` and has `{data}`, `lenses` had `{lense}` and has
  `{lens}`. Most names, such as those of `users`, `roles` and `categories`, stay.
- Run `laravel wayfinder:generate` and look at the difference: without one of those routes there is none, and `--check`
  stays green. With one, a call by name, `show({ cach: 1 })`, becomes `show({ cache: 1 })`, which the type check finds;
  a call by position, `show(1)`, stays.
- The package has no tables.

## 0.5.1 – 2026-12-24

### Documentation

- The list of what changes when Laravel for Rust ships its own Wayfinder follows the draft as it is now
  ([laravel/rust-framework#631](https://github.com/laravel/rust-framework/pull/631)): its `wayfinder:generate` stops
  with an error at this package's `index.ts` until it is deleted; calls with a value, `show(post.slug)`, stay; and the
  types of the props derive its `Wayfinder` instead of `ts_rs::TS`, also those of other crates.

### Upgrading

Nothing to change. The generated files stay the same.

## 0.5.0 – 2026-12-23

The package runs on `laravel-rust` 0.5. Nothing else changes: the derives, the command and the TypeScript it writes
stay the same. `laravel-rust-wayfinder-macros` doesn't depend on the framework and stays at 0.2.3.

### Upgrading

This release requires laravel-rust 0.5. Upgrade the application to laravel-rust 0.5 first, as its `docs/upgrade.md`
describes, and raise this dependency to `0.5` in the same step: an application on laravel-rust 0.5 can't use a package
built for 0.4. Nothing else changes in the application.

## 0.4.2 – 2026-12-18

### Documentation

- The README is short: what the package does, a quick start, what happens when Laravel for Rust ships its own and its
  status, with a note at the top that this is a community package, not made by Laravel. The reference moved to the
  guide on docs.rs (`docs/guide.md`, the crate documentation), whose examples compile as doctests.
- The crate metadata of both crates links the documentation and says it is a community package.
  `laravel-rust-wayfinder-macros` is 0.2.3, with only this change.
- The quick start first names what the package needs, with Laravel for Rust 0.4 and Rust 1.99, and its steps run in
  the order shown.

## 0.4.1 – 2026-12-17

### Fixed

- A wildcard first in a route's URI, such as `/{*page}`, can't make a link to another host: a value starting with `/`
  gave `//evil.example/…`, which a browser reads as a URL without its scheme. The runtime encodes that leading slash
  as `%2F`, and the route gets the same value.

### Changed

- The tooling's `package.json` names the crate's version again, and a test keeps them together.

## 0.4.0 – 2026-12-17

The package runs on `laravel-rust` 0.4, which closes several request and WebSocket memory amplification paths, and the
provider's two names deprecated in 0.3.5 are gone.

### Upgrading

This release requires laravel-rust 0.4. Upgrade the application to laravel-rust 0.4 first, as its `docs/upgrade.md`
describes, and raise this dependency to `0.4` in the same step: an application on laravel-rust 0.4 can't use a package
built for 0.3. If the application still calls `page_modules()` or `page(..)` on `WayfinderServiceProvider`, rename
them to `with_page_modules()` and `with_page_without_props(..)`, which do the same. The generated files stay the same.

### Changed

- Requires `laravel-rust` 0.4. `laravel-rust-wayfinder-macros` stays at 0.2.2.

### Removed

- `WayfinderServiceProvider::page_modules()` and `page(..)`, deprecated since 0.3.5: use `with_page_modules()` and
  `with_page_without_props(..)`.

### Documentation

- The README shows only the code of its examples: what they need around them to compile is in
  `docs/readme-examples.md`, which the doctests compile, and `tests/readme.rs` keeps both READMEs showing the same
  code. docs.rs still shows the README as the crate's page. The crate ships the file, so its doctests compile from the
  published crate too.

## 0.3.5 – 2026-12-13

The provider's two switches for `page-modules.ts` get names that say what they do, the command's summary names the
routes of generic handlers in one line, and every example in the README compiles.

### Upgrading

Raise the version to `0.3.5`. `page_modules()` and `page(..)` still work, with a deprecation warning: rename them to
`with_page_modules()` and `with_page_without_props(..)`, which do the same. The old names go in the next minor release.

A note that 0.3.3 should have carried: since 0.3.3, `wayfinder:generate` and `--check` stop at a page prop named like a
shared prop or like Inertia's `errors`, which they let through before. A build that was green may turn red after
`cargo update`. Rename the page's prop. Before, Inertia gave the page its own prop in place of the shared one while
the types claimed both: a bug the check makes visible, which is why it came as a patch.

### Added

- `WayfinderServiceProvider::with_page_modules()` and `with_page_without_props(..)`, the new names of `page_modules()`
  and `page(..)`. `page_modules()` read like a getter and switched writing on; `page(..)` added a page and switched
  `page-modules.ts` on as well.

### Deprecated

- `WayfinderServiceProvider::page_modules()` and `page(..)`, until the next minor release.

### Changed

- The routes of generic handlers get one line in the summary, with how many there are and the first of them, instead
  of one line each: an application whose packages have generic handlers got dozens.
- US spelling in the documentation and the command's warning: "is it misspelled?".
- The README's Rust examples compile as doctests, without running.
- The 0.3.0 entry says the derives come out "with the same version": `laravel-rust-wayfinder-macros` has versions of
  its own, and this crate depends on exactly one of them; this release brings it to 0.2.2.
- CI checks with `cargo shear` that no dependency and no source file goes unused.
- Long functions of the command, the page types and the derive are split into named steps.

## 0.3.4 – 2026-12-12

### Fixed

- The README no longer says that the framework's own Wayfinder draft leaves page props untyped: it types them, and
  shared props, since December 2026. Nor does it say that the draft shares this crate's import paths, which held for
  the earlier draft only.

## 0.3.3 – 2026-12-11

### Fixed

- A page prop named like a shared prop stops `wayfinder:generate` and `--check`, and the command names the page, its
  component, the prop and who shares it. Inertia lays a page's props over the shared ones, so the page got its own in
  place of the shared one, with a type that claimed both. Shared are the fields of the `SharedProps` struct and
  Inertia's `errors`; props a middleware adds next to the struct, such as laravel-rust-localization's, aren't checked.

## 0.3.2 – 2026-12-10

The pages of a build: `wayfinder/page-modules.ts`, a loader for each page the program renders, for Inertia's `resolve`.

### Added

- `WayfinderServiceProvider::page_modules()`: the command also writes `wayfinder/page-modules.ts`, with a loader for
  each `#[derive(Page)]` the program contains, so a page a Cargo feature leaves out isn't bundled. Without it the file
  isn't written, and one from an earlier run is removed.
- `WayfinderServiceProvider::page("Error")`: a component the application renders without `#[derive(Page)]`, such as
  the error page of its Inertia middleware, gets a loader and no props type. It switches `page_modules()` on, the only
  file that uses it. One without a file stops the command, as a page's does.

### Upgrading

Nothing to do: without `page_modules()` the command writes what it wrote before.

## 0.3.1 – 2026-12-10

The framework's timestamps, decimals and UUIDs reach TypeScript as `string` without `#[ts(as = "String")]`.

### Added

- `#[typescript]`, in place of `#[derive(ts_rs::TS)]` on a type the props use: it derives ts-rs's `TS` and writes
  `laravel::time::Timestamp` and `laravel::numeric::Decimal` as `string`, also inside `Option`, `Vec`, maps, tuples
  and enum variants. ts-rs has no `TS` for either (it supports `jiff` 0.2, the framework uses `jiff` 1), and only
  ts-rs or the framework could add one. The macro knows them by name and has the compiler confirm each: a type of
  your own named `Timestamp` or `Decimal` is a compile error that says how to describe it, and an alias stays
  ts-rs's to refuse, as before. A field with `#[ts(as)]`, `#[ts(type)]`, `#[serde(with)]` or
  `#[serde(serialize_with)]` is left as it is.
- `laravel::str::Uuid` implements `TS` as `string`, through ts-rs's `uuid-impl` feature, with `#[derive(TS)]` too.

### Upgrading

Nothing to do: types that derive `TS` and carry `#[ts(as = "String")]` generate the same TypeScript as before. To
drop the attributes, replace `TS` in the type's `#[derive(..)]` with `#[typescript]` above it, and remove
`#[ts(as = "String")]` and `#[ts(as = "Option<String>")]` from its `Timestamp` and `Decimal` fields;
`wayfinder:generate --check` confirms that `pages.ts` stays the same.

### Changed

- The macros crate, `laravel-rust-wayfinder-macros`, is 0.2.1, with `#[typescript]` added.
- New dependency: ts-rs's `uuid-impl` feature, with `uuid` 1, which the framework depends on already.

### Semver

A patch release that only adds: `#[typescript]`, and `TS` for `uuid::Uuid`, which no application's own impl can
clash with, since only ts-rs or `uuid` may implement it. Everything that compiled with 0.3.0 compiles the same, so
packages that depend on 0.3 share this release with the application.

## 0.3.0 – 2026-12-09

The package runs on laravel-rust 0.3.

### Upgrading

1. Upgrade the application to laravel-rust 0.3 first, as its `docs/upgrade.md` describes, and raise this dependency
   to `0.3` in the same step: the earlier releases of this package need laravel-rust 0.2.
2. Nothing changes in how you use the package.

### Changed

- Requires laravel-rust 0.3.

### Semver

A minor release: the framework's types are part of the public API, and they are those of laravel-rust 0.3. Every
function of the package and its signature stay.

## 0.2.0 – 2026-12-05

Page props. A minor version, because the crate's public API grows (new types, derives and a generated
file) and the command may now stop where 0.1 wrote: when a page registered with `#[derive(Page)]` has
no component. An application without page structs generates the same files as with 0.1 and needs no
change.

### Added

- `#[derive(Page)]` with `#[page("users/Index")]`: a struct per Inertia page, whose fields are its
  props, or a unit struct for a page without props. The derive gives it `COMPONENT`, `into_props()`
  and `render()` of its own, so the component belongs to the type instead of a string, and no trait
  clashes with the framework's `laravel::inertia::Page`. `#[page(omit_if_none)]` leaves out an
  `Option` that is `None`.
- `Deferred<T>`: a deferred prop as a field, with `group` and `rescue`.
- `#[derive(SharedProps)]`: the props every page shares, with an `into_props()` of their own, typed
  as `SharedData`.
- `wayfinder:generate` writes `resources/js/wayfinder/pages.ts` when the application has page
  structs: a type per page, the types their props use (through ts-rs), `SharedData`,
  `PagePropsByComponent` and `PageProps<'users/Index'>`. `--check` covers the file.
- The command stops, writing nothing, when a page's component has no file under `resources/js/pages`,
  when two pages share a component, when two types share a TypeScript name, when a type or page is
  named like what the file declares itself (`PageProps`, `PagePropsByComponent`, `SharedData`), or
  when there are two `SharedProps`.
- The derives live in a second crate, `laravel-rust-wayfinder-macros`, released with the same version.
- New dependencies: `ts-rs` 12 (MIT), `inventory` 0.3 and `serde` 1, the latter two already in every
  framework application; and the framework's `inertia` feature, which new applications have on.

### What an application does

- Nothing, to keep 0.1's behaviour. To type a page: `cargo add ts-rs@12`, derive `Serialize` and
  `ts_rs::TS` on the types its props use, give the page a struct with `#[derive(Page)]`, render it
  with `.render()`, and type the component with `PageProps<'..'>` from `@/wayfinder/pages`.
- Mark `laravel::time::Timestamp` and `laravel::numeric::Decimal` fields `#[ts(as = "String")]`, or
  `#[ts(as = "Option<String>")]` for an `Option`: ts-rs supports `jiff` 0.2, the framework uses
  `jiff` 1. On a page struct itself they don't work; put them in a type of your own.
- ts-rs is public API: the types your props use implement its `TS`. A new major version of ts-rs
  comes with a new minor version of this crate.

### Changed, compared with the draft

- The draft's typed page props needed changes to the framework; these need none. The types that page
  props use come from ts-rs rather than from a type mapper of this crate's own, which
  laravel/rust-framework#631 is writing for the framework.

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
