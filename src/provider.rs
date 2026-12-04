use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::command::Generate;

/// Adds the `wayfinder:generate` command, which writes a TypeScript action for each handler.
///
/// The provider registers nothing else: no route, no middleware, nothing that runs while the
/// application serves requests.
///
/// ```no_run
/// use laravel::Application;
/// use laravel_rust_wayfinder::WayfinderServiceProvider;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(WayfinderServiceProvider::new().except(["app::http::handlers::internal"]));
///     });
/// ```
#[derive(Debug, Clone)]
pub struct WayfinderServiceProvider {
    except: Vec<String>,
}

impl WayfinderServiceProvider {
    /// The framework's own handlers (`laravel::…`) and those of `laravel-rust-devtools` get no
    /// action: a page never links to them.
    #[must_use]
    pub fn new() -> Self {
        Self {
            except: vec!["laravel".to_owned(), "laravel_rust_devtools".to_owned()],
        }
    }

    /// Leave out the handlers in these modules, such as `app::http::handlers::internal`, or a
    /// single handler, such as `app::http::handlers::health::show`, in addition to the
    /// framework's and the developer tools'.
    #[must_use]
    pub fn except(mut self, modules: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.except.extend(modules.into_iter().map(Into::into));
        self
    }
}

impl Default for WayfinderServiceProvider {
    fn default() -> Self {
        Self::new()
    }
}

/// The modules and handlers [`WayfinderServiceProvider::except`] leaves out, for the command.
#[derive(Debug)]
pub(crate) struct Except(pub(crate) Vec<String>);

impl Except {
    pub(crate) fn contains(&self, handler: &str) -> bool {
        self.0.iter().any(|module| {
            handler
                .strip_prefix(module.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
    }
}

impl ServiceProvider for WayfinderServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(Except(self.except.clone()));
        app.commands().add::<Generate>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_leaves_out_its_handlers_but_not_its_namesakes() {
        let except = Except(vec!["laravel".to_owned(), "app::handlers::health::show".to_owned()]);

        assert!(except.contains("laravel::workflow::resume"));
        assert!(except.contains("app::handlers::health::show"));
        assert!(!except.contains("laravel_rust_permissions::roles::index"));
        assert!(!except.contains("app::handlers::health::show_all"));
    }
}
