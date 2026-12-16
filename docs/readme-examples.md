# The README's examples, compiled

The README shows each example as you would write it. Here each one, under the README's section it stands in, has
what it needs around it to compile, in lines starting with `#` that rustdoc hides: `cargo test --doc --all-features` compiles them,
and `tests/readme.rs` checks that both READMEs show the same code as these, the German one with its comments
translated.

## Example 1 – Register the provider

```rust,no_run
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(WayfinderServiceProvider::new());
    });
```

## Example 2 – What only your application knows

```rust,no_run
use laravel_rust_wayfinder::WayfinderServiceProvider;

WayfinderServiceProvider::new().except(["app::http::handlers::internal", "app::http::handlers::health::show"]);
```

## Example 3 – Page props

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

## Example 4 – What a field may be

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

## Example 5 – What a field may be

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

## Example 6 – Shared props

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

## Example 7 – Pages of a build

```rust,no_run
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        // The error page of the Inertia middleware renders without a #[derive(Page)].
        providers.add(WayfinderServiceProvider::new().with_page_modules().with_page_without_props("Error"));
    });
```
