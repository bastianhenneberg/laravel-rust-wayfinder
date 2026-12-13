//! `#[derive(Page)]` and `#[derive(SharedProps)]`: the props a handler renders, and the
//! `wayfinder/pages.ts` that `wayfinder:generate` writes from them. The generated file is compared
//! with `tests/fixtures/generated/wayfinder/pages.ts`, which the frontend checks type-check; run
//! with `WAYFINDER_BLESS=1` to rewrite it after an intended change.
//!
//! The pages register themselves for the whole test binary, so they live in this file of their own,
//! away from the route tests.

// Helpers outside `#[test]` count as test code for clippy only inside `cfg(test)`, where they may panic.
#![cfg(test)]

use std::fs;
use std::path::Path;

use laravel::Application;
use laravel::crypt::{Cipher, Encrypter};
use laravel::http::Request;
use laravel::inertia::{self, Props};
use laravel::numeric::Decimal;
use laravel::routing::Router;
use laravel::str::Uuid;
use laravel::testing::{MakesConsoleRequests, MakesHttpRequests};
use laravel::time::Timestamp;
use laravel::view::Html;
use laravel_rust_wayfinder::{Deferred, Page, SharedProps, WayfinderServiceProvider, typescript};
use serde::Serialize;
use tempfile::TempDir;
use ts_rs::TS;

/// Whether an account may sign in.
#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "snake_case")]
enum Status {
    Active,
    OnHold,
}

/// When a record was made, which a listed user carries along.
#[derive(Serialize, TS)]
struct Stamps {
    #[ts(as = "String")]
    created_at: laravel::time::Timestamp,
    #[ts(as = "Option<String>")]
    deleted_at: Option<laravel::time::Timestamp>,
}

/// A user, as the list shows one.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
struct ListedUser {
    id: i64,
    display_name: String,
    #[serde(rename = "mail")]
    email: String,
    #[serde(skip)]
    #[expect(dead_code, reason = "a field the browser must never see")]
    password_hash: String,
    avatar: Option<String>,
    /// Only for super administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_super_admin: Option<bool>,
    status: Status,
    #[serde(flatten)]
    stamps: Stamps,
}

/// One page of a longer list, named as the generated file once named its own map of pages.
#[derive(Serialize, TS)]
struct Pages<T> {
    items: Vec<T>,
    total: u64,
}

/// A notice above the list.
#[derive(Serialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Notice {
    #[expect(dead_code, reason = "a variant only the TypeScript needs here")]
    Info {
        text: String,
    },
    Warning {
        text: String,
        until: String,
    },
}

/// What a user owes, in the framework's types that ts-rs has no `TS` for.
#[typescript]
#[derive(Serialize)]
struct Invoice {
    id: Uuid,
    total: Decimal,
    sent_at: Option<Timestamp>,
    reminders: Vec<laravel::time::Timestamp>,
    /// Described by hand, as before `#[typescript]`.
    #[ts(as = "Option<String>")]
    paid_at: Option<Timestamp>,
    #[serde(with = "laravel::time::fmt::serde::timestamp::second::required")]
    #[ts(type = "number")]
    due_at: Timestamp,
    delivery: Delivery,
}

/// How an invoice reached the user.
#[typescript]
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Delivery {
    #[expect(dead_code, reason = "a variant only the TypeScript needs here")]
    Mail {
        opened_at: Option<Timestamp>,
    },
    Post(Timestamp),
}

/// The users an administrator may edit.
#[derive(Page)]
#[page("users/Index")]
struct Index {
    users: Pages<ListedUser>,
    statuses: Vec<Status>,
    notice: Option<Notice>,
    /// Where the button for a new user leads.
    create: String,
    #[page(omit_if_none)]
    super_admins: Option<Pages<String>>,
    activity: Deferred<Vec<String>>,
    invoices: Vec<Invoice>,
}

#[derive(Page)]
#[page("super-admin/Theme")]
struct Theme {
    r#type: String,
}

/// What every page knows.
#[derive(SharedProps)]
struct Shared {
    name: String,
    /// The signed-in user, if any.
    user: Option<ListedUser>,
}

fn user() -> ListedUser {
    ListedUser {
        id: 7,
        display_name: "Taylor".to_owned(),
        email: "taylor@example.com".to_owned(),
        password_hash: "secret".to_owned(),
        avatar: None,
        is_super_admin: None,
        status: Status::OnHold,
        stamps: Stamps {
            created_at: Timestamp::UNIX_EPOCH,
            deleted_at: None,
        },
    }
}

fn index(super_admins: Option<Pages<String>>) -> Index {
    Index {
        users: Pages {
            items: vec![user()],
            total: 1,
        },
        statuses: vec![Status::Active, Status::OnHold],
        notice: super_admins.as_ref().map(|_| Notice::Warning {
            text: "Super administrators see each other.".to_owned(),
            until: "2027-01-01".to_owned(),
        }),
        create: "/users/create".to_owned(),
        super_admins,
        activity: Deferred::new(async || Ok(vec!["signed in".to_owned()])).group("activity"),
        invoices: vec![Invoice {
            id: Uuid::nil(),
            total: "12.50".parse().unwrap(),
            sent_at: Some(Timestamp::UNIX_EPOCH),
            reminders: Vec::new(),
            paid_at: None,
            due_at: Timestamp::UNIX_EPOCH,
            delivery: Delivery::Post(Timestamp::UNIX_EPOCH),
        }],
    }
}

/// A handler's module, which imports the framework's `Page` as well as the derive.
mod handlers {
    use laravel::inertia::Page;
    use laravel_rust_wayfinder::Page;

    use super::{Pages, index};

    #[derive(Page)]
    #[page("Home")]
    pub struct Home;

    pub async fn home() -> Page {
        Home.render()
    }

    pub async fn users() -> Page {
        index(None).render()
    }

    pub async fn super_admins() -> Page {
        index(Some(Pages {
            items: vec!["Jess".to_owned()],
            total: 1,
        }))
        .render()
    }
}

struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn root_view(&self, page: &inertia::RootPage<'_>) -> laravel::Result<Html> {
        Ok(Html::raw(format!(
            "<!DOCTYPE html><html><head>{}</head><body>{}</body></html>",
            page.head(),
            page.body()
        )))
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the framework's trait is async, and these props need nothing awaited"
    )]
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(Shared {
            name: "Wayfinder".to_owned(),
            user: None,
        }
        .into_props())
    }
}

fn routes(route: &mut Router) {
    route.get("/", handlers::home);
    route.get("/users", handlers::users);
    route.get("/super-admins", handlers::super_admins);
}

fn app(base_path: &Path) -> Application {
    app_with(base_path, WayfinderServiceProvider::new())
}

fn app_with(base_path: &Path, wayfinder: WayfinderServiceProvider) -> Application {
    Application::configure()
        .with_config({
            let base_path = base_path.to_owned();
            move |config, _| {
                config.app.key = Some(Encrypter::generate_key(Cipher::Aes256Cbc));
                config.app.base_path = base_path;
            }
        })
        .with_providers(|providers| {
            providers.add(wayfinder);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .create()
}

/// A directory of its own for each test, with a component for each page, removed when the test ends.
fn with_pages() -> TempDir {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    for page in ["users/Index.tsx", "super-admin/Theme.vue", "Home.jsx"] {
        let path = dir.path().join("resources/js/pages").join(page);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "export default function Page() {}\n").unwrap();
    }
    dir
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path.as_ref()).unwrap_or_else(|error| panic!("{}: {error}", path.as_ref().display()))
}

#[tokio::test]
async fn the_props_of_each_page_are_generated() {
    let dir = with_pages();

    app(dir.path())
        .command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("Generated the props of 3 pages in resources/js/wayfinder/pages.ts.")
        .assert_error_output_contains(": 2 files changed, 0 removed.");

    let generated = read(dir.path().join("resources/js/wayfinder/pages.ts"));
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/generated/wayfinder/pages.ts");
    if std::env::var_os("WAYFINDER_BLESS").is_some() {
        fs::write(&fixture, &generated).unwrap();
    }
    assert_eq!(
        generated,
        read(&fixture),
        "{} is out of date: run with WAYFINDER_BLESS=1",
        fixture.display()
    );
}

#[tokio::test]
async fn check_passes_once_the_props_are_generated_and_fails_when_they_change() {
    let dir = with_pages();
    let app = app(dir.path());

    app.command("wayfinder:generate --check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The route actions and page props in resources/js are out of date");

    app.command("wayfinder:generate").await.assert_successful();
    app.command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains(": 0 files changed, 0 removed.")
        .assert_error_output_contains("Generated the props of 3 pages in resources/js/wayfinder/pages.ts, unchanged.");
    app.command("wayfinder:generate --check")
        .await
        .assert_successful()
        .assert_error_output_contains("The route actions and page props in resources/js are up to date.");

    let pages = dir.path().join("resources/js/wayfinder/pages.ts");
    fs::write(&pages, read(&pages).replace("mail: string", "email: string")).unwrap();
    app.command("wayfinder:generate --check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("resources/js/wayfinder/pages.ts");
}

#[tokio::test]
async fn a_page_without_its_component_stops_the_command_before_it_writes() {
    let dir = with_pages();
    fs::remove_file(dir.path().join("resources/js/pages/super-admin/Theme.vue")).unwrap();

    for command in ["wayfinder:generate", "wayfinder:generate --check"] {
        app(dir.path())
            .command(command)
            .await
            .assert_exit_code(1)
            .assert_error_output_contains(
                "These pages have no component in resources/js/pages, so nothing was written:",
            )
            .assert_output_contains("`super-admin/Theme`, rendered by `pages::Theme`")
            .assert_output_contains("Correct the component in `#[page(..)]`, or create the page.");
    }
    assert!(!dir.path().join("resources/js/wayfinder").exists());
    assert!(!dir.path().join("resources/js/actions").exists());
}

#[tokio::test]
async fn a_page_renders_its_fields_as_props() {
    let dir = with_pages();

    app(dir.path())
        .get("/users")
        .await
        .assert_inertia()
        .component("users/Index")
        .equals("users.total", 1)
        .equals("users.items.0.displayName", "Taylor")
        .equals("users.items.0.mail", "taylor@example.com")
        .equals("users.items.0.status", "on_hold")
        .equals("users.items.0.created_at", "1970-01-01T00:00:00Z")
        .equals("users.items.0.deleted_at", serde_json::Value::Null)
        .missing("users.items.0.password_hash")
        .missing("users.items.0.is_super_admin")
        .equals("statuses", serde_json::json!(["active", "on_hold"]))
        .equals("notice", serde_json::Value::Null)
        .equals("create", "/users/create")
        .missing("super_admins")
        .missing("activity")
        .deferred("activity", &["activity"])
        .equals("invoices.0.id", "00000000-0000-0000-0000-000000000000")
        .equals("invoices.0.total", "12.50")
        .equals("invoices.0.sent_at", "1970-01-01T00:00:00Z")
        .equals("invoices.0.paid_at", serde_json::Value::Null)
        .equals("invoices.0.due_at", 0)
        .equals("invoices.0.delivery.post", "1970-01-01T00:00:00Z")
        .equals("name", "Wayfinder")
        .equals("user", serde_json::Value::Null);
}

#[tokio::test]
async fn an_omitted_prop_is_sent_once_it_has_a_value_and_a_deferred_one_when_asked_for() {
    let dir = with_pages();

    let page = app(dir.path()).get("/super-admins").await.assert_inertia();
    page.equals("super_admins.items", serde_json::json!(["Jess"]))
        .equals("notice.type", "warning");
    page.load_deferred_props()
        .await
        .equals("activity", serde_json::json!(["signed in"]));
}

#[tokio::test]
async fn a_page_without_props_is_a_unit_struct() {
    let dir = with_pages();

    app(dir.path())
        .get("/")
        .await
        .assert_inertia()
        .component("Home")
        .equals("name", "Wayfinder")
        .missing("users");
}

#[test]
fn a_page_knows_its_component() {
    assert_eq!(Index::COMPONENT, "users/Index");
    assert_eq!(Theme::COMPONENT, "super-admin/Theme");
    assert_eq!(handlers::Home::COMPONENT, "Home");
    let props = Theme {
        r#type: "dark".to_owned(),
    }
    .into_props();
    assert!(props.contains_key("type"));
}

fn with_page_modules() -> WayfinderServiceProvider {
    WayfinderServiceProvider::new()
        .with_page_modules()
        .with_page_without_props("Error")
}

#[tokio::test]
async fn page_modules_load_each_page_the_application_renders() {
    let dir = with_pages();
    fs::write(
        dir.path().join("resources/js/pages/Error.tsx"),
        "export default function Error() {}\n",
    )
    .unwrap();

    app_with(dir.path(), with_page_modules())
        .command("wayfinder:generate")
        .await
        .assert_successful();

    let modules = read(dir.path().join("resources/js/wayfinder/page-modules.ts"));
    assert!(
        modules.starts_with("// Generated by `wayfinder:generate`. Do not edit.\n"),
        "{modules}"
    );
    assert!(
        modules.ends_with(
            "export const pageModules = {\n\
             \x20   'Error': () => import('../pages/Error'),\n\
             \x20   'Home': () => import('../pages/Home'),\n\
             \x20   'super-admin/Theme': () => import('../pages/super-admin/Theme.vue'),\n\
             \x20   'users/Index': () => import('../pages/users/Index'),\n\
             } satisfies Record<string, () => Promise<unknown>>;\n"
        ),
        "{modules}"
    );
    assert!(
        !read(dir.path().join("resources/js/wayfinder/pages.ts")).contains("Error"),
        "a page without props gets no type"
    );
}

#[tokio::test]
async fn without_page_modules_none_are_written_and_an_earlier_file_is_taken_away() {
    let dir = with_pages();
    fs::write(
        dir.path().join("resources/js/pages/Error.tsx"),
        "export default function Error() {}\n",
    )
    .unwrap();
    let modules = dir.path().join("resources/js/wayfinder/page-modules.ts");

    app(dir.path()).command("wayfinder:generate").await.assert_successful();
    assert!(!modules.exists());

    app_with(dir.path(), with_page_modules())
        .command("wayfinder:generate")
        .await
        .assert_successful();
    assert!(modules.exists());

    app(dir.path())
        .command("wayfinder:generate --check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("resources/js/wayfinder/page-modules.ts");
    app(dir.path())
        .command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains(", 1 removed.");
    assert!(!modules.exists());
    assert!(dir.path().join("resources/js/wayfinder/pages.ts").exists());
}

#[tokio::test]
async fn a_page_the_application_names_without_its_component_stops_the_command() {
    let dir = with_pages();

    app_with(
        dir.path(),
        WayfinderServiceProvider::new().with_page_without_props("Eror"),
    )
    .command("wayfinder:generate")
    .await
    .assert_exit_code(1)
    .assert_output_contains("`Eror`, rendered by `WayfinderServiceProvider::with_page_without_props`");
    assert!(!dir.path().join("resources/js/wayfinder").exists());
}

#[test]
#[expect(deprecated, reason = "the names before 0.3.5 stay until the next minor release")]
fn the_names_before_0_3_5_do_what_the_new_ones_do() {
    let new = WayfinderServiceProvider::new;
    assert_eq!(
        format!("{:?}", new().page_modules()),
        format!("{:?}", new().with_page_modules())
    );
    assert_eq!(
        format!("{:?}", new().page("Error")),
        format!("{:?}", new().with_page_without_props("Error"))
    );
}

#[tokio::test]
async fn a_page_the_application_names_switches_page_modules_on() {
    let dir = with_pages();
    fs::write(
        dir.path().join("resources/js/pages/Error.tsx"),
        "export default function Error() {}\n",
    )
    .unwrap();

    app_with(
        dir.path(),
        WayfinderServiceProvider::new().with_page_without_props("Error"),
    )
    .command("wayfinder:generate")
    .await
    .assert_successful();

    let modules = read(dir.path().join("resources/js/wayfinder/page-modules.ts"));
    assert!(
        modules.contains("'Error': () => import('../pages/Error'),"),
        "{modules}"
    );
    assert!(
        modules.contains("'users/Index': () => import('../pages/users/Index'),"),
        "{modules}"
    );
}
