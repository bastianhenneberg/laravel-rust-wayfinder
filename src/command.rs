use std::path::PathBuf;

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
        let dir = app.config().app.base_path.join(&self.path);

        for warning in selection.warnings.iter().chain(&rendered.warnings) {
            console.warn(warning);
        }

        let generated = rendered.files;
        if self.check {
            let outdated = laravel::task::spawn_blocking(move || files::outdated(&dir, &generated)).await??;
            if outdated.is_empty() {
                console.success(format!("The route actions in {} are up to date.", self.path.display()));
                return Ok(0);
            }
            console.error(format!(
                "The route actions in {} are out of date: run `wayfinder:generate`.",
                self.path.display()
            ));
            for path in outdated {
                console.line(path.display().to_string());
            }
            return Ok(1);
        }

        let written = laravel::task::spawn_blocking(move || files::write(&dir, &generated)).await??;
        for reason in &selection.left_out {
            console.info(format!("No action for {reason}."));
        }
        console.success(format!(
            "Generated the route actions for {} handlers in {}: {} files changed, {} removed.",
            rendered.actions,
            self.path.join("actions").display(),
            written.changed.len(),
            written.removed.len()
        ));
        Ok(0)
    }
}
