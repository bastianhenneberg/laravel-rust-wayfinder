# Laravel Rust Wayfinder

Your frontend links to your Rust handlers instead of typing URLs, and knows the props of each page instead of typing them out. `wayfinder:generate` writes a typed TypeScript function for each handler, so `update(user.id)` becomes `{ url: '/users/42', method: 'put' }`, and a type for the props of each Inertia page. A renamed handler, a missing parameter or a renamed prop fails `tsc` instead of breaking a link or leaving a page empty.

Typed TypeScript route functions and page props for [Laravel for Rust](https://laravel.com/rust/docs) applications, in the style of [Laravel Wayfinder](https://github.com/laravel/wayfinder).

This is a community package. It is not made, maintained or endorsed by Laravel. Deutsch: [README.de.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/README.de.md).

**Early release.** This package is young, and its API may still change before 1.0. Versions follow semver: a change that breaks your code comes with a new minor version (0.x) and a note in CHANGELOG.md. It is already in use in a real application. Report vulnerabilities privately as described in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/SECURITY.md).

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

- **Typed.** Each function knows its route's parameters: `show()` without a user is a type error.
- **Small bundles.** Every handler is its own export, so a page bundles only the routes it imports. There is no route table for every visitor, not even on the login page.
- **Encoded like the framework.** Parameters are percent-encoded as `route!` encodes them (RFC 3986), a wildcard `{*path}` keeps its slashes, and `.` or `..` can't leave the route.
- **Props from Rust types.** A page's props are a struct with `#[derive(Page)]`; the compiler checks the handler, and `tsc` checks the page.
- **No runtime cost.** The package adds one console command, and derives that only build the props a handler renders.

## Origin

The generator and its TypeScript runtime are adapted from the Wayfinder draft for Laravel for Rust ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT), which was closed without being merged. The import paths and the `{ url, method }` shape are the draft's; the framework's current draft is a design of its own (see [Why a struct, and why ts-rs](#why-a-struct-and-why-ts-rs)). Compared with the draft it reads only the framework's public route table, so it runs on the released `laravel-rust` 0.3. The draft's typed page props needed changes to the framework; version 0.2 types them with derives of its own instead (see [Page props](#page-props)). See `CHANGELOG.md`.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.3
- For page props: [`ts-rs`](https://crates.io/crates/ts-rs) 12 in your application, for the types your props use
- TypeScript in the frontend (tested with 7). No npm package: the runtime comes with the crate, and the command writes it into your application.

## 1. Install

```sh
cargo add laravel-rust-wayfinder
```

## 2. Register the provider

In `src/app.rs`, in the `Application::configure()` chain:

```rust,no_run
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(WayfinderServiceProvider::new());
    });
```

## 3. Migrate

Nothing to migrate: the package has no tables.

## 4. Connect users

Nothing to connect: the package doesn't know your users. Who may open a route is still decided on the server, by its middleware and policies. A link a user may not see is a reason to leave it out of the page, not to hide its URL: the bundle of an admin page contains its URLs either way.

## 5. What only your application knows

Which handlers a page may link to. Leave out modules or single handlers with `except`:

```rust,no_run
use laravel_rust_wayfinder::WayfinderServiceProvider;

WayfinderServiceProvider::new().except(["app::http::handlers::internal", "app::http::handlers::health::show"]);
```

## 6. Switch it on

Generate the functions, and commit them:

```sh
laravel wayfinder:generate
```

The package has no feature flag: it adds a console command and nothing that runs while the application serves requests, so there is nothing to switch.

## What is generated

Each module of handlers gets a file at its path, and each handler is exported in camelCase:

| Handler | Import |
| --- | --- |
| `app::http::handlers::users::show` | `import { show } from '@/actions/app/http/handlers/users'` |
| `app::http::handlers::profile::two_factor::store` | `import { store } from '@/actions/app/http/handlers/profile/two_factor'` |
| `laravel_rust_permissions::roles::index` | `import { index } from '@/actions/laravel_rust_permissions/roles'` |

A package's routes are generated with the prefix your application gave them. A handler named after a JavaScript reserved word, such as `delete`, is exported as `deleteMethod`. Each file also has a default export of all its functions, but import them one by one: only then does the bundler leave out the rest.

The functions go in `resources/js/actions`, and the small runtime they share in `resources/js/wayfinder/index.ts`. Only files that start with the command's header, `` // Generated by `wayfinder:generate`. Do not edit. ``, are ever replaced or removed; your own files and directories there stay. If a file of your own sits where a generated file goes, or a symbolic link lies on the way to one, the command writes nothing and names the path, so you can move it. Each file is written under a new random name next to it (`.wayfinder-…`) and then renamed into place, so Vite never sees it half written; if writing fails, that file is removed again. A run killed while writing can't remove it: the next run names such a `.wayfinder-…` file, and you delete it. A handler with a Unicode name, such as `grüße::sag_über`, gets its function too, as every Rust identifier (Unicode's XID) is a TypeScript one: `sagÜber` in `…/grüße.ts`. File names are compared in Unicode's composed form (NFC), in which Rust writes identifiers, so a file system that lists them decomposed, as macOS's HFS+ does, changes nothing. On Linux a composed and a decomposed name are two files: a decomposed copy of a generated file, as one copied from such a Mac, stays until you delete it.

Some routes get no function, and the command says why:

- Closures, redirects and views have no handler to import.
- A route that answers every method, as a fallback does.
- A generic handler, which has no single function to import.
- The framework's own handlers (`laravel::…`), those of `laravel-rust-devtools`, and those in `except`. An entry in `except` that matches no handler gets a warning, in case it's misspelled.
- A handler with more than one URI, which `route!` can't link to either: the command warns about it.
- Two handlers whose names are the same in camelCase, such as `show_user` and `showUser`: the command warns about them.

## Using the functions

### Parameters

Parameters fill the route's placeholders as `route!` fills them: a domain's first, then the path's. Pass a single value, an array in order, or an object by name:

```ts
// route.get("/posts/{post}/comments/{comment}", comments::show);

show([1, 2]); // { url: '/posts/1/comments/2', method: 'get' }
show({ post: 1, comment: 2 });
```

Trailing optional parameters may be left out but not skipped: `/archive/{year?}/{month?}` can't link to a month without a year. A missing parameter is a type error, and throws an error, as an empty one does. So does a value more than the route has placeholders, as with `route!`. A parameter named after a model field, `{post:slug}`, takes the value itself: `show(post.slug)`.

### Query strings

```ts
index.url({ query: { page: 2, tags: ['rust', 'php'] } }); // '/users?page=2&tags%5B%5D=rust&tags%5B%5D=php'
show(1, { query: { tab: 'posts' } }); // { url: '/users/1?tab=posts', method: 'get' }
index.url({ mergeQuery: { page: 3, sort: null } }); // keeps the page's other parameters, drops `sort`
```

Arrays and nested objects use the bracket syntax the framework's `Query<T>` reads, and booleans become `1` and `0`. When rendering on the server there is no current page, so `mergeQuery` only adds.

### Methods and forms

A function uses its route's first method and has one function per method:

```ts
// route.on(&[Method::PUT, Method::PATCH], "/users/{user}", users::update);

update(1); // { url: '/users/1', method: 'put' }
update.patch(1); // { url: '/users/1', method: 'patch' }
```

HTML forms can only send `GET` and `POST`, so `form` spoofs `PUT`, `PATCH` and `DELETE` with `_method`, which the framework reads:

```tsx
update.form(1); // { action: '/users/1?_method=PUT', method: 'post' }

<form {...update.form(user.id)}>…</form>;
```

The function alone says the method: a `_method` in a query or a parameter is dropped, as the framework would read it from the query string and turn a `POST` into another method.

Inertia's `<Form>`, `useForm` and `router` take the plain function: `<Form action={update(user.id)}>`.

## Page props

A page's props are a struct, one per page. `#[derive(Page)]` names the page's component, builds its props field by field, and registers it for `wayfinder:generate`:

```rust,no_run
use laravel::inertia::Page;
# use laravel::prelude::route;
use laravel_rust_wayfinder::Page;
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
pub struct ListedUser {
    name: String,
    email: String,
    /// Only a super administrator sees the others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_super_admin: Option<bool>,
}

/// The users an administrator may edit.
#[derive(Page)]
#[page("users/Index")]
pub struct Index {
    users: Vec<ListedUser>,
    /// Where the button for a new user leads.
    create: String,
}

pub async fn index() -> laravel::Result<Page> {
    let users = Vec::new(); // …
    Ok(Index { users, create: route!(create)? }.render())
}
# async fn create() -> &'static str { "" }
```

The derive gives the struct `COMPONENT`, `into_props()` and `render()` of its own, so there is no trait to import, and the derive sits next to the framework's `Page` without a clash: one is a macro, the other a type. A page without props is a unit struct: `#[derive(Page)] #[page("Home")] struct Home;`.

`wayfinder:generate` writes `resources/js/wayfinder/pages.ts`: a type for each page, named after its component, the types its props use, and `PageProps`, which finds a page's props by its component:

```ts
export type ListedUser = { name: string, email: string, 
/**
 * Only a super administrator sees the others.
 */
is_super_admin?: boolean | null, };

/** The users an administrator may edit. */
export type UsersIndex = {
    users: Array<ListedUser>;
    /** Where the button for a new user leads. */
    create: string;
};
```

```tsx
import { type PageProps } from '@/wayfinder/pages';

export default function Index({ users, create }: PageProps<'users/Index'>) { … }
```

A prop that a handler leaves out or renames is a compile error in the handler; one the page reads under an old name is a type error in the page. The component, too, is checked: when `resources/js/pages` has no page for a component, both `wayfinder:generate` and `--check` stop and name it, instead of the page failing with a `500` in production.

### What a field may be

- Any type that implements `Serialize` and `ts_rs::TS`: your own with `#[typescript]` (see below) or `#[derive(Serialize, TS)]`, and the standard library's (`String`, numbers, `bool`, `Option`, `Vec`, maps). The serde attributes `rename`, `rename_all`, `skip`, `flatten`, `tag` and `untagged` shape the TypeScript as they shape the JSON.
- `i64` and `u64` are `number`, as JSON sends them, not ts-rs's default `bigint`.
- A field with `skip_serializing_if` is only optional in TypeScript with `#[serde(default, skip_serializing_if = "..")]` or `#[ts(optional)]` (`#[ts(optional_fields)]` on the struct for all its `Option`s); without either, ts-rs takes it for one that is always there.
- `laravel::time::Timestamp` and `laravel::numeric::Decimal` are `string`, as JSON sends them, also inside an `Option`, a `Vec` or a map, in a type of your own that has `#[typescript]` in place of `#[derive(TS)]`. Directly on a page struct they don't work, since `#[derive(Page)]` takes no `#[ts(..)]`: put them in such a type. ts-rs has no `TS` for them (it supports `jiff` 0.2, the framework uses `jiff` 1), and only ts-rs or the framework could add one, so `#[typescript]` writes `#[ts(as = "String")]` on such a field for you. It knows them by name and has the compiler confirm each one: a type of your own named `Timestamp` or `Decimal` is a compile error until you describe it with `#[ts(as = "..")]`. An alias (`type When = Timestamp`) hides the name, so the field stays ts-rs's and fails to compile as it did before: name the type itself, or mark the field. A field that says how it is written already, with `#[ts(as)]`, `#[ts(type)]`, `#[serde(with)]` or `#[serde(serialize_with)]`, is left as it is, so a timestamp sent as seconds stays yours to type. `laravel::str::Uuid` is `string` everywhere, with or without `#[typescript]`.

  ```rust,no_run
  use laravel::time::Timestamp;
  use laravel_rust_wayfinder::typescript;
  # use serde::Serialize;

  #[typescript]
  #[derive(Serialize)]
  pub struct ListedNote {
      title: String,
      updated_at: Timestamp,          // updated_at: string
      archived_at: Option<Timestamp>, // archived_at: string | null
  }
  ```

  Types that still derive `TS` with `#[ts(as = "String")]` by hand keep working as they are.
- ts-rs doesn't follow every serde attribute, and then writes TypeScript that doesn't match the JSON, without a warning: `#[serde(skip_serializing)]` (the field stays), `#[serde(rename(serialize = ".."))]` (the old name stays), `#[serde(serialize_with = "..")]` or `with` (the field's own type), `#[serde(into = "..")]` (the struct's fields). Say the same to ts-rs: `#[ts(skip)]`, `#[ts(rename = "..")]`, `#[ts(as = "..")]`.
- `#[page(omit_if_none)]` on an `Option<T>` leaves the prop out when it is `None`, for a prop only some users may see; the page gets `name?: T`.
- `Deferred<T>` is fetched right after the first render, as Inertia's deferred props are; the page gets `name?: T` until it arrives:

```rust,no_run
use laravel_rust_wayfinder::{Deferred, Page};

#[derive(Page)]
#[page("Dashboard")]
pub struct Dashboard {
    greeting: String,
    visits: Deferred<u64>,
}

# async fn visits() -> laravel::Result<u64> { Ok(0) }
# fn dashboard(greeting: String) -> laravel::inertia::Page {
Dashboard { greeting, visits: Deferred::new(async move || visits().await).group("stats") }.render()
# }
```

`.group("..")` fetches it with the others of its group, and `.rescue()` leaves only this prop out when it fails.

### Shared props

The props every page receives, from your Inertia middleware, are a struct with `#[derive(SharedProps)]`. Their type is `SharedData`:

```rust,no_run
# use laravel::inertia::Props;
# use laravel_rust_wayfinder::SharedProps;
#[derive(SharedProps)]
pub struct Shared {
    name: String,
    sidebar_open: bool,
}

# fn package_props() -> Props { Props::new() }
# fn share(name: String, sidebar_open: bool) -> laravel::Result<Props> {
let mut shared = Shared { name, sidebar_open }.into_props();
shared.extend(package_props()); // a package's own, such as laravel_rust_localization::inertia::shared(&["app"])
Ok(shared)
# }
```

Tell Inertia about them once, with whatever packages add next to them:

```ts
import { type SharedData } from '@/wayfinder/pages';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: SharedData;
    }
}
```

### Names

Two types with one TypeScript name, two pages with one component, or two `SharedProps` stop the command before it writes, and it names both. So does a type or page named like what the file declares itself: `PageProps`, `PagePropsByComponent` and `SharedData`. Rename a type with `#[ts(rename = "..")]`.

A page prop named like a shared prop stops it too: Inertia lays a page's props over the shared ones, so the page would get its own in place of the shared one, such as a page's `links` in place of the layout's link to sign out. Rename the page's prop. Shared means the fields of your `#[derive(SharedProps)]` struct and `errors`, which Inertia shares with every page. Props your middleware adds next to the struct, such as laravel-rust-localization's `locale`, `locales`, `localeSwitcher` and `translations`, aren't known to the command and aren't checked.

### Why a struct, and why ts-rs

`props! {}` builds props without a type, so nothing can describe them. A struct describes them, and a serializable struct can be rendered as it is too, but then the component stays a string and a field can't be deferred: `#[derive(Page)]` builds the props field by field instead. The TypeScript of the types the props use comes from [ts-rs](https://github.com/Aleph-Alpha/ts-rs), the most widely used crate for it, stable and MIT-licensed; this crate writes only the page types, `SharedData` and `PageProps`.

ts-rs is part of this crate's public API: the types your props use implement its `TS`, so a new major version of ts-rs comes with a new minor version of this crate.

The framework's own Wayfinder draft ([laravel/rust-framework#631](https://github.com/laravel/rust-framework/pull/631), open) types models, enums and form input with a `#[derive(Wayfinder)]` of its own, and since December 2026 page props and, with `#[wayfinder(shared)]`, shared props as well. The struct per page is the part that stays when an application moves to it: only the derive on the types its props use changes.

## Pages of a build

Inertia finds a page's component with `import.meta.glob('./pages/**/*.tsx')`, which bundles every file under `pages/`, whether the program renders it or not. An application whose Cargo features leave parts out, with their handlers and pages, can resolve from what the program renders instead: with `with_page_modules()`, the command also writes `wayfinder/page-modules.ts`, a loader for each page, each loaded on its first visit.

```rust,no_run
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        // The error page of the Inertia middleware renders without a #[derive(Page)].
        providers.add(WayfinderServiceProvider::new().with_page_modules().with_page_without_props("Error"));
    });
```

```ts
import { createInertiaApp } from '@inertiajs/react';
import type { ComponentType } from 'react';
import { pageModules } from '@/wayfinder/page-modules';

const pages: Partial<Record<string, () => Promise<unknown>>> = pageModules;

createInertiaApp({
    resolve: async (name) => {
        const load = pages[name];
        if (!load) {
            throw new Error(`This build renders no page ${name}`);
        }
        const page = (await load()) as { default: ComponentType };

        return page.default;
    },
});
```

The file has a page for each `#[derive(Page)]` the program contains, from the application and from packages, and each component named with `with_page_without_props(..)`, which gets no props type. A page left out of the build is in neither `pages.ts` nor `page-modules.ts`, so the bundler leaves it out with everything only it imports, and a type check that starts from your entry, not from `pages/**`, doesn't see it either. A component named with `with_page_without_props(..)` that has no file stops the command, as a page's does. Without `with_page_modules()` or `with_page_without_props(..)` the file isn't written, and one an earlier run wrote is removed.

All packages and the application have to use one minor version of this crate: each minor version collects its own pages, and a page derived with another one is missing from the file.

## Without Inertia

Nothing changes: the functions return plain URLs and methods. Use `show.url(id)` in an `<a href>`, `update.form(id)` on a `<form>`, or `fetch(show.url(id))`.

## Console commands

| Command | What it does |
| --- | --- |
| `wayfinder:generate` | Writes the functions into `resources/js`. |
| `wayfinder:generate --path frontend/src` | Writes them somewhere else, relative to the application. |
| `wayfinder:generate --check` | Writes nothing, and fails with the files that would change. Run it in CI. |

Routes only change when the application is compiled again, so generate the functions after a change to your routes, and on start in development, before `serve`:

```sh
laravel wayfinder:generate && laravel serve
```

In CI, check that the committed files are current, so the frontend can be type-checked and built without compiling Rust:

```sh
laravel wayfinder:generate --check
```

## Configuration

| Builder method | Default | What it does |
| --- | --- | --- |
| `except([..])` | `laravel`, `laravel_rust_devtools` | Leaves out the handlers of these modules, or these handlers, in addition to the defaults. |
| `with_page_modules()` | off | Also writes `wayfinder/page-modules.ts`, see [Pages of a build](#pages-of-a-build). |
| `with_page_without_props("Error")` | none | A component the application renders without `#[derive(Page)]`, for `page-modules.ts`; switches `with_page_modules()` on. |

## Testing

The generated files are part of your application: test your pages with them as they are. In a Rust test, `app.command("wayfinder:generate --check").await.assert_successful()` fails when someone changed a route and forgot to generate.

## Limitations

- A parameter takes a value, not a model: `show(post.slug)` for `{post:slug}`, not `show(post)`.
- A page's props are one struct; a page rendered with `props! {}` gets no type.
- Lazy, optional and merged props have no field type yet: render such a page with `props! {}`.
- A handler with more than one URI gets no function, as `route!` can't link to it either.
- `.form()` for a `GET` route with a query: the browser replaces the action's query string with the form's fields.

## Developing

```sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
WAYFINDER_BLESS=1 cargo test --test generate --test pages   # rewrite the fixtures after an intended change
TRYBUILD=overwrite scripts/rust-like-ci.sh                  # rewrite the derives' expected errors, with CI's Rust
npm ci && npm run check && npm test             # the runtime: types, format, lint, Vitest
cargo deny check
scripts/rust-like-ci.sh                         # CI's Rust job with the Rust CI pins, in Docker
```

Tests need no database, no `.env` and no server. `tests/fixtures/route-urls.json` holds the URLs the framework's `route!` builds for about 400 calls of the fixture routes; the runtime's tests build the same calls with the generated functions and must get the same URLs or errors.

## License

MIT. See `LICENSE`.
