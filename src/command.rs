use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use laravel::Application;
use laravel::console::{Console, clap};
use laravel::container::Inject;

use crate::provider::Except;
use crate::{files, routes, typescript};

/// Generate a TypeScript action for each handler, in `actions/`, and the runtime they share, in
/// `wayfinder/index.ts`.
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
    async fn handle(self, app: &Application, except: Inject<Except>, console: &mut Console) -> laravel::Result<u8> {
        let selection = routes::select(app.routes().iter(), &except);
        let rendered = typescript::render(&selection.actions);
        let base = app.config().app.base_path.clone();
        let dir = base.join(&self.path);
        let shown = |path: &Path| path.strip_prefix(&base).unwrap_or(path).display().to_string();

        for warning in selection.warnings.iter().chain(&rendered.warnings) {
            console.warn(warning.to_string());
        }

        let generated = Arc::new(rendered.files);
        let in_the_way = blocking(&dir, &generated, files::in_the_way).await?;
        if !in_the_way.is_empty() {
            console.error(format!(
                "These paths in {} are in the way of the route actions, so nothing was written:",
                self.path.display()
            ));
            for found in in_the_way {
                console.line(format!("{}: {}", shown(&found.path), found.reason));
            }
            console.line(
                "Move or rename what is yours, and replace a link by the directory it points to; delete a file only if \
                 the command may write it. Then run `wayfinder:generate` again.",
            );
            return Ok(1);
        }

        for leftover in blocking(&dir, &generated, |dir, _| files::leftovers(dir)).await? {
            console.warn(format!(
                "{}: a temporary file left by an interrupted run; delete it.",
                shown(&leftover)
            ));
        }

        if self.check {
            let outdated = blocking(&dir, &generated, files::outdated).await?;
            if outdated.is_empty() {
                console.success(format!("The route actions in {} are up to date.", self.path.display()));
                return Ok(0);
            }
            console.error(format!(
                "The route actions in {} are out of date: run `wayfinder:generate`.",
                self.path.display()
            ));
            for path in outdated {
                console.line(shown(&path));
            }
            return Ok(1);
        }

        let written = blocking(&dir, &generated, files::write).await?;
        for reason in &selection.left_out {
            console.info(format!("No action for {reason}."));
        }
        console.success(format!(
            "Generated the route actions for {} in {}: {} changed, {} removed.",
            crate::counted(rendered.actions, "handler"),
            self.path.join("actions").display(),
            crate::counted(written.changed.len(), "file"),
            written.removed.len()
        ));
        Ok(0)
    }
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
