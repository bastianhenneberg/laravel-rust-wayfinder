//! `wayfinder:generate` against an application's route table. The generated files are compared
//! with `tests/fixtures/generated/actions`, which the runtime's tests import and type-check; run
//! with `WAYFINDER_BLESS=1` to rewrite them after an intended change.

// Helpers outside `#[test]` count as test code for clippy only inside `cfg(test)`, where they may panic.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::Application;
use laravel::crypt::{Cipher, Encrypter};
use laravel::http::Method;
use laravel::routing::Router;
use laravel::testing::MakesConsoleRequests;
use laravel_rust_wayfinder::WayfinderServiceProvider;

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
    route.get("/closure", || async { "closure" });
    route.redirect("/old", "/users");
    route.fallback(|| async { laravel::abort(404) });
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
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "generate-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl std::ops::Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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
    let dir = TempDir::new();

    app(&dir, WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("Generated the route actions for 13 handlers in resources/js/actions")
        .assert_error_output_contains("`generate::pages::shared` handles more than one route (/one, /two)")
        .assert_error_output_contains(
            "`generate::pages::showUser` and `generate::pages::show_user` share the TypeScript name `showUser`",
        )
        .assert_error_output_contains(
            "`generate::pages::delete` and `generate::pages::delete_method` share the TypeScript name `deleteMethod`",
        )
        .assert_error_output_contains("`generate::pages::missing`: answers every method")
        .assert_error_output_contains("`generate::generic::show<u8>`: a generic handler has no function to import")
        .assert_error_output_contains("No action for 3 routes without a handler (closures, redirects, views).");

    let generated = dir.join("resources/js/actions");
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
    let dir = TempDir::new();

    app(&dir, WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_successful();

    let runtime = read(dir.join("resources/js/wayfinder/index.ts"));
    let source = read(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/wayfinder.ts"));
    assert_eq!(
        runtime,
        format!("// Generated by `wayfinder:generate`. Do not edit.\n{source}")
    );
}

#[tokio::test]
async fn except_leaves_out_the_handlers_of_a_module() {
    let dir = TempDir::new();

    app(&dir, WayfinderServiceProvider::new().except(["generate::internal"]))
        .command("wayfinder:generate")
        .await
        .assert_successful()
        .assert_error_output_contains("Generated the route actions for 12 handlers")
        .assert_error_output_contains(
            "routes of handlers in `except` (laravel, laravel_rust_devtools, generate::internal)",
        );

    assert!(!dir.join("resources/js/actions/generate/internal.ts").exists());
    assert!(dir.join("resources/js/actions/generate/users.ts").exists());
}

#[tokio::test]
async fn an_entry_in_except_that_matches_no_handler_is_warned_about() {
    let dir = TempDir::new();

    app(
        &dir,
        WayfinderServiceProvider::new().except(["generate::intenral", "generate::users::show"]),
    )
    .command("wayfinder:generate")
    .await
    .assert_successful()
    .assert_error_output_contains("`generate::intenral` in `except` matches no handler: is it misspelt?");
}

#[tokio::test]
async fn check_fails_while_the_actions_are_out_of_date_and_writes_nothing() {
    let dir = TempDir::new();
    let app = app(&dir, WayfinderServiceProvider::new());

    app.command("wayfinder:generate --check")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The route actions in resources/js are out of date: run `wayfinder:generate`.")
        .assert_output_contains("resources/js/actions/generate/users.ts");
    assert!(!dir.join("resources/js").exists());

    app.command("wayfinder:generate").await.assert_successful();
    app.command("wayfinder:generate --check")
        .await
        .assert_successful()
        .assert_error_output_contains("The route actions in resources/js are up to date.");

    fs::write(dir.join("resources/js/actions/generate/users.ts"), "edited").unwrap();
    app.command("wayfinder:generate --check").await.assert_exit_code(1);
}

#[tokio::test]
async fn generating_again_changes_only_what_changed_and_keeps_files_of_your_own() {
    let dir = TempDir::new();
    let app = app(&dir, WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let actions = dir.join("resources/js/actions");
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
    let dir = TempDir::new();
    let app = app(&dir, WayfinderServiceProvider::new());
    app.command("wayfinder:generate").await.assert_successful();

    let js = dir.join("resources/js");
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
    let dir = TempDir::new();
    let elsewhere = TempDir::new();
    let actions = dir.join("resources/js/actions");
    fs::create_dir_all(&actions).unwrap();
    std::os::unix::fs::symlink(&*elsewhere, actions.join("generate")).unwrap();

    app(&dir, WayfinderServiceProvider::new())
        .command("wayfinder:generate")
        .await
        .assert_exit_code(1)
        .assert_output_contains(
            "resources/js/actions/generate: a symbolic link, which the command doesn't write through",
        );

    assert!(fs::read_dir(&*elsewhere).unwrap().next().is_none());
    assert!(!dir.join("resources/js/wayfinder").exists());
}

#[tokio::test]
async fn path_writes_somewhere_else_in_the_application() {
    let dir = TempDir::new();

    app(&dir, WayfinderServiceProvider::new())
        .command("wayfinder:generate --path frontend/src")
        .await
        .assert_successful()
        .assert_error_output_contains("in frontend/src/actions");

    assert!(dir.join("frontend/src/actions/generate/users.ts").exists());
    assert!(dir.join("frontend/src/wayfinder/index.ts").exists());
}
