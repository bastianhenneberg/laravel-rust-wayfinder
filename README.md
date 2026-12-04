# Laravel Rust Wayfinder

Your frontend links to your Rust handlers instead of typing URLs. `wayfinder:generate` writes a typed TypeScript function for each handler, so `update(user.id)` becomes `{ url: '/users/42', method: 'put' }`, and a renamed handler or a missing parameter fails `tsc` instead of breaking a link.

Typed TypeScript route functions for [Laravel for Rust](https://laravel.com/rust/docs) applications, in the style of [Laravel Wayfinder](https://github.com/laravel/wayfinder).

This is a community package. It is not made, maintained or endorsed by Laravel. Deutsch: [README.de.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/README.de.md).

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

- **Typed.** Each function knows its route's parameters: `show()` without a user is a type error.
- **Small bundles.** Every handler is its own export, so a page bundles only the routes it imports. There is no route table for every visitor, not even on the login page.
- **Encoded like the framework.** Parameters are percent-encoded as `route!` encodes them (RFC 3986), a wildcard `{*path}` keeps its slashes, and `.` or `..` can't leave the route.
- **No runtime cost.** The package adds one console command. Nothing runs while the application serves requests.

## Origin

The generator and its TypeScript runtime are adapted from the Wayfinder draft for Laravel for Rust ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT), which was closed without being merged. The import paths and the `{ url, method }` shape are the same, so should the framework ship it one day, pages keep working. Compared with the draft it reads only the framework's public route table, so it runs on the released `laravel-rust` 0.2, and it leaves out the draft's typed page props. See `CHANGELOG.md`.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.2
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

The functions go in `resources/js/actions`, and the small runtime they share in `resources/js/wayfinder/index.ts`. Only files that start with the command's header, the line that says they are generated, are ever replaced or removed; your own files in those directories stay.

Some routes get no function, and the command says why:

- Closures, redirects and views have no handler to import.
- A route that answers every method, as a fallback does.
- A generic handler, which has no single function to import.
- The framework's own handlers (`laravel::…`), those of `laravel-rust-devtools`, and those in `except`.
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

Trailing optional parameters may be left out but not skipped: `/archive/{year?}/{month?}` can't link to a month without a year. A missing or empty parameter throws an error, and is a type error first. A parameter named after a model field, `{post:slug}`, takes the value itself: `show(post.slug)`.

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

Inertia's `<Form>`, `useForm` and `router` take the plain function: `<Form action={update(user.id)}>`.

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

## Testing

The generated files are part of your application: test your pages with them as they are. In a Rust test, `app.command("wayfinder:generate --check").await.assert_successful()` fails when someone changed a route and forgot to generate.

## Developing

```sh
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
WAYFINDER_BLESS=1 cargo test --test generate   # rewrite tests/fixtures/generated after an intended change
npm ci && npm run check && npm test             # the runtime: types, format, lint, Vitest
cargo deny check
scripts/rust-like-ci.sh                         # CI's Rust job with the Rust CI pins, in Docker
```

Tests need no database, no `.env` and no server.

## License

MIT. See `LICENSE`.
