//! `wayfinder:generate` against an application's route table. The generated files are compared
//! with `tests/fixtures/generated/actions`, which the runtime's tests import and type-check, and
//! the URLs `route!` builds for many values with `tests/fixtures/route-urls.json`, which the
//! runtime's tests build with those files. Run with `WAYFINDER_BLESS=1` to rewrite both after an
//! intended change.

// Helpers outside `#[test]` count as test code for clippy only inside `cfg(test)`, where they may panic.
#![cfg(test)]
#![expect(
    clippy::disallowed_script_idents,
    reason = "handlers named with a middle dot and a combining mark, which clippy takes for other scripts"
)]

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::crypt::{Cipher, Encrypter};
use laravel::http::Method;
use laravel::routing::Router;
use laravel::testing::{MakesConsoleRequests, MakesHttpRequests};
use laravel_rust_wayfinder::WayfinderServiceProvider;
use serde_json::{Value, json};
use tempfile::TempDir;

mod users {
    pub async fn index() {}
    pub async fn show() {}
    pub async fn update() {}
    pub async fn delete() {}
}

mod files {
    pub async fn show() {}
}

mod archive {
    pub async fn show() {}
}

mod profiles {
    pub async fn show() {}
}

mod teams {
    pub async fn show() {}
}

mod packages {
    pub async fn show() {}
}

mod posts {
    pub async fn show() {}
}

mod probes {
    pub async fn options_only() {}
}

mod pages {
    pub async fn shared() {}
    pub async fn show_user() {}
    #[expect(non_snake_case, reason = "collides with `show_user` in camelCase")]
    pub async fn showUser() {}
    pub async fn delete() {}
    /// Collides with `delete`, which is exported as `deleteMethod`.
    pub async fn delete_method() {}
    pub async fn missing() {}
}

mod internal {
    pub async fn health() {}
}

mod home {
    pub async fn show() {}
}

/// Rust's identifiers may be Unicode, and so may TypeScript's: also with a middle dot or a combining mark
/// without a composed form (`x̂`), which aren't alphanumeric.
mod grüße {
    pub async fn sag_über() {}
    pub async fn punkt·genau() {}
    pub async fn x̂_achse() {}
}

mod generic {
    pub async fn show<T: Default + std::fmt::Debug>() -> String {
        format!("{:?}", T::default())
    }
}

fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/users", users::index);
    route.get("/users/{user}", users::show);
    route.on(&[Method::PUT, Method::PATCH], "/users/{user}", users::update);
    route.delete("/users/{user}", users::delete);
    route.get("/files/{*path}", files::show);
    route.get("/archive/{year?}/{month?}", archive::show);
    route.get("/user-{id}", profiles::show);
    route.get("/café/{post:slug}", posts::show);
    route.options("/probe", probes::options_only);
    // A reserved word, which can't label a tuple element in TypeScript.
    route.get("/packages/{package}", packages::show);
    route.get("/grüße", grüße::sag_über);
    route.get("/grüße/punkt", grüße::punkt·genau);
    route.get("/grüße/achse", grüße::x̂_achse);
    route.domain("{team}.example.com").group(|route| {
        route.get("/members/{member}", teams::show);
    });
    route.get("/one", pages::shared);
    route.get("/two", pages::shared);
    route.get("/show-user", pages::show_user);
    route.get("/show-user-again", pages::showUser);
    route.get("/pages/delete", pages::delete);
    route.get("/pages/delete-method", pages::delete_method);
    route.any("/pages/missing", pages::missing);
    route.get("/internal/health", internal::health);
    route.get("/generic", generic::show::<u8>);
    route.get("/generic/wide", generic::show::<u16>);
    route.get("/closure", || async { "closure" });
    route.redirect("/old", "/users");
    route.fallback(|| async { laravel::abort(404) });
}

/// Compares `wanted` with the fixture at `path`, or writes it there with `WAYFINDER_BLESS=1`.
fn assert_fixture(path: &Path, wanted: &str) {
    if std::env::var_os("WAYFINDER_BLESS").is_some() {
        fs::write(path, wanted).unwrap();
    }
    assert_eq!(
        read(path),
        wanted,
        "{} is out of date: run with WAYFINDER_BLESS=1",
        path.display()
    );
}

fn app(base_path: &Path, provider: WayfinderServiceProvider) -> Application {
    Application::configure()
        .with_config({
            let base_path = base_path.to_owned();
            move |config, _| {
                config.app.key = Some(Encrypter::generate_key(Cipher::Aes256Cbc));
                config.app.base_path = base_path;
            }
        })
        .with_providers(move |providers| {
            providers.add(provider);
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .create()
}

/// A directory of its own for each test, removed when the test ends.
fn temp_dir() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path.as_ref()).unwrap_or_else(|error| panic!("{}: {error}", path.as_ref().display()))
}

/// Every file under `dir`, by its path relative to it.
fn tree(dir: &Path) -> Vec<(PathBuf, String)> {
    fn walk(root: &Path, dir: &Path, files: &mut Vec<(PathBuf, String)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                files.push((path.strip_prefix(root).unwrap().to_owned(), read(&path)));
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, dir, &mut files);
    files.sort();
    files
}

#[tokio::test]
async fn an_action_is_generated_for_each_handler_module() {
    let dir = temp_dir();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("Generated the route actions for 16 handlers in resources/js/actions")
        .assert_error_output_contains("`generate::pages::shared` handles more than one route (/one, /two)")
        .assert_error_output_contains(
            "`generate::pages::showUser` and `generate::pages::show_user` share the TypeScript name `showUser`",
        )
        .assert_error_output_contains(
            "`generate::pages::delete` and `generate::pages::delete_method` share the TypeScript name `deleteMethod`",
        )
        .assert_error_output_contains("`generate::pages::missing`: answers every method")
        .assert_error_output_contains(
            "No action for 2 routes of generic handlers, such as `generate::generic::show<u8>`: a generic handler has \
             no function to import.",
        )
        .assert_error_output_contains("No action for 3 routes without a handler (closures, redirects, views).")
        .assert_error_output_missing("show<u16>");

    let generated = dir.path().join("resources/js/actions");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/generated/actions");
    if std::env::var_os("WAYFINDER_BLESS").is_some() {
        let _ = fs::remove_dir_all(&fixtures);
        for (path, contents) in tree(&generated) {
            let path = fixtures.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
    }
    assert_eq!(tree(&generated), tree(&fixtures));
}

#[tokio::test]
async fn the_runtime_is_written_next_to_the_actions() {
    let dir = temp_dir();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_successful();

    let runtime = read(dir.path().join("resources/js/wayfinder/index.ts"));
    let source = read(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/wayfinder.ts"));
    assert_eq!(
        runtime,
        format!("// Generated by `wayfinder:generate`. Do not edit.\n{source}")
    );
}

#[tokio::test]
async fn except_leaves_out_the_handlers_of_a_module() {
    let dir = temp_dir();

    app(
        dir.path(),
        WayfinderServiceProvider::new().except(["generate::internal"]),
    )
    .command("wayfinder:generate")
    .await
    .assert_successful()
    .assert_error_output_contains("Generated the route actions for 15 handlers")
    .assert_error_output_contains(
        "routes of handlers in `except` (laravel, laravel_rust_devtools, generate::internal)",
    );

    assert!(!dir.path().join("resources/js/actions/generate/internal.ts").exists());
    assert!(dir.path().join("resources/js/actions/generate/users.ts").exists());
}

#[tokio::test]
async fn an_entry_in_except_that_matches_no_handler_is_warned_about() {
    let dir = temp_dir();

    app(
        dir.path(),
        WayfinderServiceProvider::new().except(["generate::intenral", "generate::users::show"]),
    )
    .command("wayfinder:generate")
    .await
    .assert_successful()
    .assert_error_output_contains("`generate::intenral` in `except` matches no handler: is it misspelled?");
}

#[tokio::test]
async fn check_fails_while_the_actions_are_out_of_date_and_writes_nothing() {
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());

    app.command("wayfinder:generate --check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The route actions in resources/js are out of date: run `wayfinder:generate`.")
        .assert_output_contains("resources/js/actions/generate/users.ts");
    assert!(!dir.path().join("resources/js").exists());

    app.command("wayfinder:generate").await.assert_successful();
    app.command("wayfinder:generate --check")
        .await
        .assert_successful()
        .assert_error_output_contains("The route actions in resources/js are up to date.");

    fs::write(dir.path().join("resources/js/actions/generate/users.ts"), "edited").unwrap();
    app.command("wayfinder:generate --check").await.assert_exit_code(1);
}

#[tokio::test]
async fn generating_again_changes_only_what_changed_and_keeps_files_of_your_own() {
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let actions = dir.path().join("resources/js/actions");
    fs::create_dir_all(actions.join("generate/gone")).unwrap();
    fs::write(
        actions.join("generate/gone/handlers.ts"),
        "// Generated by `wayfinder:generate`. Do not edit.\nexport {};\n",
    )
    .unwrap();
    fs::write(actions.join("generate/mine.ts"), "export const mine = 1;\n").unwrap();
    fs::create_dir_all(actions.join("empty_of_mine")).unwrap();

    app.command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("in resources/js/actions: 0 files changed, 1 removed.");

    assert!(!actions.join("generate/gone").exists());
    assert_eq!(read(actions.join("generate/mine.ts")), "export const mine = 1;\n");
    assert!(actions.join("empty_of_mine").is_dir());
}

#[tokio::test]
async fn a_file_of_your_own_where_an_action_goes_stops_the_command_before_it_writes() {
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let js = dir.path().join("resources/js");
    fs::write(js.join("actions/generate/users.ts"), "export const mine = 1;\n").unwrap();
    fs::write(js.join("wayfinder/index.ts"), "export const runtime = 'mine';\n").unwrap();
    fs::remove_file(js.join("actions/generate/files.ts")).unwrap();

    for command in ["wayfinder:generate", "wayfinder:generate --check"] {
        app.command(command)
            .await
            .assert_exit_code(1)
            .assert_error_output_contains(
                "These paths in resources/js are in the way of the route actions, so nothing was written:",
            )
            .assert_output_contains(
                "resources/js/actions/generate/users.ts: doesn't start with the line that says the command wrote it",
            )
            .assert_output_contains("resources/js/wayfinder/index.ts: doesn't start with the line")
            .assert_output_contains("Move or rename what is yours");
    }

    assert_eq!(read(js.join("actions/generate/users.ts")), "export const mine = 1;\n");
    assert_eq!(read(js.join("wayfinder/index.ts")), "export const runtime = 'mine';\n");
    assert!(!js.join("actions/generate/files.ts").exists());
}

#[cfg(unix)]
#[tokio::test]
async fn a_symbolic_link_on_the_way_is_not_written_through() {
    let dir = temp_dir();
    let elsewhere = temp_dir();
    let actions = dir.path().join("resources/js/actions");
    fs::create_dir_all(&actions).unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), actions.join("generate")).unwrap();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_exit_code(1)
        .assert_output_contains(
            "resources/js/actions/generate: a symbolic link, which the command doesn't write through",
        );

    assert!(fs::read_dir(elsewhere.path()).unwrap().next().is_none());
    assert!(!dir.path().join("resources/js/wayfinder").exists());
}

#[tokio::test]
async fn a_file_where_the_actions_directory_goes_stops_the_command_before_it_writes() {
    let dir = temp_dir();
    let js = dir.path().join("resources/js");
    fs::create_dir_all(&js).unwrap();
    fs::write(js.join("actions"), "mine\n").unwrap();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_exit_code(1)
        .assert_output_contains("resources/js/actions: a file where the command needs a directory");

    assert_eq!(read(js.join("actions")), "mine\n");
    assert!(!js.join("wayfinder").exists());
}

#[tokio::test]
async fn a_directory_where_an_action_goes_stops_the_command() {
    let dir = temp_dir();
    fs::create_dir_all(dir.path().join("resources/js/actions/generate/users.ts")).unwrap();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_exit_code(1)
        .assert_output_contains("resources/js/actions/generate/users.ts: a directory where the command writes a file");

    assert!(!dir.path().join("resources/js/wayfinder").exists());
}

#[cfg(unix)]
#[tokio::test]
async fn a_symbolic_link_of_yours_among_the_actions_stays() {
    let dir = temp_dir();
    let elsewhere = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let generated = "// Generated by `wayfinder:generate`. Do not edit.\nexport {};\n";
    let theirs = elsewhere.path().join("theirs.ts");
    fs::write(&theirs, generated).unwrap();
    let link = dir.path().join("resources/js/actions/generate/linked.ts");
    std::os::unix::fs::symlink(&theirs, &link).unwrap();

    app.command("wayfinder:generate").await.assert_successful();

    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(read(&theirs), generated);
}

#[tokio::test]
async fn a_temporary_file_left_by_a_killed_run_is_named_and_kept() {
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let actions = dir.path().join("resources/js/actions/generate/.wayfinder-AbC123");
    let runtime = dir.path().join("resources/js/wayfinder/.wayfinder-XyZ789");
    fs::write(
        &actions,
        "// Generated by `wayfinder:generate`. Do not edit.\nexport con",
    )
    .unwrap();
    fs::write(&runtime, "").unwrap();

    for command in ["wayfinder:generate", "wayfinder:generate --check"] {
        app.command(command)
            .await
            .assert_successful()
            .assert_error_output_contains(
                "resources/js/actions/generate/.wayfinder-AbC123: a temporary file left by an interrupted run; delete it.",
            )
            .assert_error_output_contains("resources/js/wayfinder/.wayfinder-XyZ789: a temporary file left");
    }
    assert!(actions.exists() && runtime.exists());
}

#[tokio::test]
async fn a_generated_file_listed_in_decomposed_form_is_not_stale() {
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    // How macOS's HFS+ lists `grüße.ts`, which is written composed.
    let actions = dir.path().join("resources/js/actions/generate");
    let decomposed = actions.join("gru\u{308}\u{df}e.ts");
    fs::rename(actions.join("grüße.ts"), &decomposed).unwrap();
    fs::copy(&decomposed, actions.join("grüße.ts")).unwrap();

    app.command("wayfinder:generate --check").await.assert_successful();
    app.command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("0 files changed, 0 removed.");
    assert!(decomposed.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn generated_files_get_the_permissions_of_any_new_file() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = temp_dir();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_successful();

    let actions = dir.path().join("resources/js/actions/generate");
    fs::write(actions.join("new.txt"), "").unwrap();
    let mode = |name: &str| fs::metadata(actions.join(name)).unwrap().permissions().mode();
    assert_eq!(mode("users.ts"), mode("new.txt"));
}

#[cfg(unix)]
#[tokio::test]
async fn a_file_the_command_cant_read_is_an_error_not_a_file_of_yours() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = temp_dir();
    let app = app(dir.path(), WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let users = dir.path().join("resources/js/actions/generate/users.ts");
    fs::set_permissions(&users, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&users).is_ok() {
        // Past the harness's capture, so nobody takes the test for one that checked something.
        writeln!(
            std::io::stderr(),
            "skipped a_file_the_command_cant_read_is_an_error_not_a_file_of_yours: root reads every file"
        )
        .unwrap();
        return;
    }

    for command in ["wayfinder:generate", "wayfinder:generate --check"] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains("can't read")
            .assert_output_missing("doesn't start with the line");
    }
}

#[tokio::test]
async fn path_writes_somewhere_else_in_the_application() {
    let dir = temp_dir();

    app(dir.path(), WayfinderServiceProvider::new())
        .command("wayfinder:generate --path frontend/src")
        .await
        .assert_successful()
        .assert_error_output_contains("in frontend/src/actions");

    assert!(dir.path().join("frontend/src/actions/generate/users.ts").exists());
    assert!(dir.path().join("frontend/src/wayfinder/index.ts").exists());
}

/// The values the URLs are built with: text the framework encodes, slashes, dots, and the empty
/// value, which counts as missing.
const VALUES: &[&str] = &[
    "1",
    "ada",
    "a b",
    "a/b",
    "a?b",
    "a#b",
    "100%",
    "%2F",
    "ünï",
    "日本",
    "🦀",
    ".",
    "..",
    "...",
    "x.y",
    ".hidden",
    "it's (fine)!*",
    "a+b&c=d",
    "~tilde",
    "a\\b",
    "\"q\"",
    "<>",
    "[x]",
    "@:;,$",
    " ",
    "\t",
    "a\nb",
    "{x}",
    "-1",
    "12345678901234567890",
    "",
];

/// Wildcard values, whose slashes stay while each segment is encoded.
const PATHS: &[&str] = &[
    "docs/read me.txt",
    "docs/../secret",
    "/leading",
    "trailing/",
    "a//b",
    "./x",
    "a/./b",
    "..",
    "../..",
    "%2E%2E/x",
    "a/%2F/b",
    "ü/日本",
];

/// Parameters for one call: none, positional ones, or named ones, where a name that isn't a
/// placeholder goes to the query string.
enum Args {
    None,
    Positional(Vec<&'static str>),
    Named(Vec<(&'static str, &'static str)>),
}

impl Args {
    fn json(&self) -> Value {
        match self {
            Args::None => json!(null),
            Args::Positional(values) => json!(values),
            Args::Named(pairs) => pairs
                .iter()
                .map(|(name, value)| ((*name).to_owned(), json!(value)))
                .collect(),
        }
    }
}

/// `route!` for a handler and [`Args`], as the runtime sees the result: a URL relative to the
/// site's root, `//host/…` on a domain, or the error.
macro_rules! route_url {
    ($handler:path, $args:expr) => {{
        let url = match $args {
            Args::None => laravel::url::route($handler, ()),
            Args::Positional(values) => match values.as_slice() {
                [a] => laravel::url::route($handler, *a),
                [a, b] => laravel::url::route($handler, (*a, *b)),
                [a, b, c] => laravel::url::route($handler, (*a, *b, *c)),
                _ => unreachable!("up to three positional values"),
            },
            Args::Named(pairs) => laravel::url::route($handler, pairs.clone()),
        };
        url.map(|url| relative(&url))
    }};
}

fn relative(url: &str) -> String {
    let url = url
        .strip_prefix("http://localhost")
        .unwrap_or_else(|| url.trim_start_matches("http:"));
    if url.is_empty() || url.starts_with('?') {
        format!("/{url}")
    } else {
        url.to_owned()
    }
}

/// Every call of the comparison and what `route!` made of it, as `tests/fixtures/route-urls.json`.
fn route_urls() -> String {
    let mut calls = Vec::new();
    let mut call = |action: &str, args: &Args, url: laravel::Result<String>| {
        calls.push(match url {
            Ok(url) => json!({ "action": action, "args": args.json(), "url": url }),
            Err(error) => json!({ "action": action, "args": args.json(), "error": error.to_string() }),
        });
    };

    for &value in VALUES {
        let one = Args::Positional(vec![value]);
        call("users.show", &one, route_url!(users::show, &one));
        call("profiles.show", &one, route_url!(profiles::show, &one));
        call("posts.show", &one, route_url!(posts::show, &one));
        call("packages.show", &one, route_url!(packages::show, &one));
        call("files.show", &one, route_url!(files::show, &one));
        call("archive.show", &one, route_url!(archive::show, &one));

        let named = Args::Named(vec![("user", value)]);
        call("users.show", &named, route_url!(users::show, &named));
        call("users.update", &named, route_url!(users::update, &named));

        let month = Args::Positional(vec!["2026", value]);
        call("archive.show", &month, route_url!(archive::show, &month));
        let team = Args::Named(vec![("team", value), ("member", "1")]);
        call("teams.show", &team, route_url!(teams::show, &team));
        let tab = Args::Named(vec![("user", "1"), ("tab", value)]);
        call("users.show", &tab, route_url!(users::show, &tab));
        let search = Args::Named(vec![("q", value)]);
        call("users.index", &search, route_url!(users::index, &search));
    }
    for &path in PATHS {
        let args = Args::Positional(vec![path]);
        call("files.show", &args, route_url!(files::show, &args));
    }
    for args in [
        Args::None,
        Args::Positional(vec!["2026", "12"]),
        Args::Positional(vec!["", "12"]),
        Args::Positional(vec!["2026", "12", "31"]),
        Args::Named(vec![("month", "12")]),
        Args::Named(vec![("year", "2026"), ("extra", "x")]),
    ] {
        call("archive.show", &args, route_url!(archive::show, &args));
    }
    for args in [
        Args::None,
        Args::Positional(vec!["1", "2"]),
        Args::Named(vec![("other", "1")]),
    ] {
        call("users.show", &args, route_url!(users::show, &args));
    }
    for args in [
        Args::Positional(vec!["ACME", "7"]),
        Args::Positional(vec!["a_b", "7"]),
        Args::Positional(vec!["acme"]),
    ] {
        call("teams.show", &args, route_url!(teams::show, &args));
    }
    let page = Args::Named(vec![("page", "2"), ("sort", "a b")]);
    call("users.index", &page, route_url!(users::index, &page));
    call("home.show", &Args::None, route_url!(home::show, &Args::None));

    format!("{:#}\n", json!(calls))
}

#[tokio::test]
async fn route_urls_are_those_the_runtime_is_compared_with() {
    let app = Application::configure()
        .with_config(|config, _| config.app.key = Some(Encrypter::generate_key(Cipher::Aes256Cbc)))
        .with_routing(|routing, _| {
            routing.web(|route| {
                routes(route);
                route.get("/route-urls", || async { route_urls() });
            });
        })
        .create();

    let response = app.get("/route-urls").await;
    response.assert_ok();

    assert_fixture(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/route-urls.json"),
        &response.text(),
    );
}

mod catch_all {
    use laravel::prelude::*;

    pub async fn show(Params(page): Params<String>) -> String {
        page
    }
}

// The runtime encodes the leading slash of such a value, where `route!` builds an absolute URL with `//` in its path:
// the route gets the same value from both.
#[tokio::test]
async fn a_wildcard_first_in_the_uri_gets_an_encoded_leading_slash_as_the_slash() {
    let app = Application::configure()
        .with_config(|config, _| config.app.key = Some(Encrypter::generate_key(Cipher::Aes256Cbc)))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/{*page}", catch_all::show);
            });
        })
        .create();

    for (path, page) in [
        ("/%2Fevil.example/x", "/evil.example/x"),
        ("//evil.example/x", "/evil.example/x"),
        ("/docs/intro", "docs/intro"),
    ] {
        let response = app.get(path).await;
        response.assert_ok();
        assert_eq!(response.text(), page, "{path}");
    }
}
