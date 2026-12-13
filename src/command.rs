use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use laravel::Application;
use laravel::console::{Console, clap};
use laravel::container::Inject;

use crate::page_modules::{self, PageModules};
use crate::page_types::{self, PageTypes};
use crate::provider::Except;
use crate::{files, routes, typescript};

/// Generate a TypeScript action for each handler, in `actions/`, the runtime they share, in
/// `wayfinder/index.ts`, and the props of each page, in `wayfinder/pages.ts`.
#[derive(clap::Parser)]
#[command(name = "wayfinder:generate")]
pub(crate) struct Generate {
    /// The directory to write to, relative to the application.
    #[arg(long, default_value = "resources/js")]
    path: PathBuf,
    /// Write nothing; fail when any file would change, as in CI.
    #[arg(long)]
    check: bool,
}

#[laravel::console::command]
impl Generate {
    async fn handle(
        self,
        app: &Application,
        except: Inject<Except>,
        page_modules: Inject<PageModules>,
        console: &mut Console,
    ) -> laravel::Result<u8> {
        let selection = routes::select(app.routes().iter(), &except);
        let rendered = typescript::render(&selection.actions);
        let pages = page_types::render();
        let base = app.config().app.base_path.clone();
        let dir = base.join(&self.path);

        for warning in selection.warnings.iter().chain(&rendered.warnings) {
            console.warn(warning.to_string());
        }

        let components = components_of(&pages, &page_modules);
        if stopped_by_pages(&pages, components.clone(), &dir, &self.path, console).await? {
            return Ok(1);
        }

        let what = if pages.file.is_some() {
            "The route actions and page props"
        } else {
            "The route actions"
        };
        let mut files = rendered.files;
        if let Some(file) = pages.file {
            files.insert(PathBuf::from(page_types::FILE), file);
        }
        if page_modules.enabled {
            let file = page_modules::render(
                &dir.join("pages"),
                components.iter().map(|(component, _)| component.as_str()),
            );
            files.insert(PathBuf::from(page_modules::FILE), file);
        }
        let generated = Arc::new(files);
        if stopped_by_paths_in_the_way(&dir, &generated, &base, &self.path, console).await? {
            return Ok(1);
        }

        for leftover in blocking(&dir, &generated, |dir, _| files::leftovers(dir)).await? {
            console.warn(format!(
                "{}: a temporary file left by an interrupted run; delete it.",
                shown(&base, &leftover)
            ));
        }

        if self.check {
            return checked(&dir, &generated, &base, &self.path, what, console).await;
        }

        let written = blocking(&dir, &generated, files::write).await?;
        for reason in &selection.left_out {
            console.info(format!("No action for {reason}."));
        }
        let pages_changed = written.changed.contains(&dir.join(page_types::FILE));
        console.success(format!(
            "Generated the route actions for {} in {}: {} changed, {} removed.",
            crate::counted(rendered.actions, "handler"),
            self.path.join("actions").display(),
            crate::counted(written.changed.len() - usize::from(pages_changed), "file"),
            written.removed.len()
        ));
        if !pages.components.is_empty() {
            console.success(format!(
                "Generated the props of {} in {}{}.",
                crate::counted(pages.components.len(), "page"),
                self.path.join(page_types::FILE).display(),
                if pages_changed { "" } else { ", unchanged" }
            ));
        }
        Ok(0)
    }
}

/// `path` as the application's developer reads it: relative to `base` where it lies inside.
fn shown(base: &Path, path: &Path) -> String {
    path.strip_prefix(base).unwrap_or(path).display().to_string()
}

/// Whether something of the developer's lies where a generated file goes, as `console` then says: nothing may be
/// written.
async fn stopped_by_paths_in_the_way(
    dir: &Path,
    generated: &Arc<BTreeMap<PathBuf, String>>,
    base: &Path,
    path: &Path,
    console: &mut Console,
) -> laravel::Result<bool> {
    let in_the_way = blocking(dir, generated, files::in_the_way).await?;
    if in_the_way.is_empty() {
        return Ok(false);
    }

    console.error(format!(
        "These paths in {} are in the way of the route actions, so nothing was written:",
        path.display()
    ));
    for found in in_the_way {
        console.line(format!("{}: {}", shown(base, &found.path), found.reason));
    }
    console.line(
        "Move or rename what is yours, and replace a link by the directory it points to; delete a file only if the \
         command may write it. Then run `wayfinder:generate` again.",
    );
    Ok(true)
}

/// `--check`: `0` when every file in `dir` is as the command would write it, else `1` with the files that are not.
async fn checked(
    dir: &Path,
    generated: &Arc<BTreeMap<PathBuf, String>>,
    base: &Path,
    path: &Path,
    what: &str,
    console: &mut Console,
) -> laravel::Result<u8> {
    let outdated = blocking(dir, generated, files::outdated).await?;
    if outdated.is_empty() {
        console.success(format!("{what} in {} are up to date.", path.display()));
        return Ok(0);
    }

    console.error(format!(
        "{what} in {} are out of date: run `wayfinder:generate`.",
        path.display()
    ));
    for outdated in outdated {
        console.line(shown(base, &outdated));
    }
    Ok(1)
}

/// Each page component the command writes something for, with what renders it: the pages, and with
/// page modules also those the application names without props.
fn components_of(pages: &PageTypes, page_modules: &PageModules) -> Vec<(String, String)> {
    let mut components: Vec<(String, String)> = pages
        .components
        .iter()
        .map(|(component, rust_name)| ((*component).to_owned(), format!("`{rust_name}`")))
        .collect();
    if page_modules.enabled {
        components.extend(page_modules.without_props.iter().map(|component| {
            (
                component.clone(),
                "`WayfinderServiceProvider::with_page_without_props`".to_owned(),
            )
        }));
    }
    components
}

/// Whether the page props can't be generated, as `console` then says: nothing may be written.
async fn stopped_by_pages(
    pages: &PageTypes,
    components: Vec<(String, String)>,
    dir: &Path,
    path: &Path,
    console: &mut Console,
) -> laravel::Result<bool> {
    if !pages.problems.is_empty() {
        console.error("The page props can't be generated, so nothing was written:");
        for problem in &pages.problems {
            console.line(problem);
        }
        return Ok(true);
    }
    let pages_dir = dir.join("pages");
    let without_page = laravel::task::spawn_blocking(move || page_types::without_page(&pages_dir, components)).await?;
    if without_page.is_empty() {
        return Ok(false);
    }
    console.error(format!(
        "These pages have no component in {}, so nothing was written:",
        path.join("pages").display()
    ));
    for (component, rust_name) in without_page {
        console.line(format!("`{component}`, rendered by {rust_name}"));
    }
    console.line("Correct the component in `#[page(..)]`, or create the page.");
    Ok(true)
}

/// Run file work off the async runtime.
async fn blocking<T: Send + 'static>(
    dir: &Path,
    files: &Arc<BTreeMap<PathBuf, String>>,
    work: fn(&Path, &BTreeMap<PathBuf, String>) -> laravel::Result<T>,
) -> laravel::Result<T> {
    let (dir, files) = (dir.to_path_buf(), Arc::clone(files));
    laravel::task::spawn_blocking(move || work(&dir, &files)).await?
}
