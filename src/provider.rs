use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::command::Generate;
use crate::page_modules::PageModules;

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
#[derive(Debug, Clone, Default)]
pub struct WayfinderServiceProvider {
    except: Vec<String>,
    page_modules: PageModules,
}

impl WayfinderServiceProvider {
    /// The framework's own handlers (`laravel::…`) and those of `laravel-rust-devtools` get no
    /// action: a page never links to them.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Leave out the handlers in these modules, such as `app::http::handlers::internal`, or a
    /// single handler, such as `app::http::handlers::health::show`, in addition to the
    /// framework's and the developer tools'. The command warns about one that matches no
    /// handler, such as a misspelled module.
    #[must_use]
    pub fn except(mut self, modules: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.except.extend(modules.into_iter().map(Into::into));
        self
    }

    /// Also write `wayfinder/page-modules.ts`: a loader for each page the application renders,
    /// for Inertia's `resolve`. A build that leaves a page out, such as one without a Cargo
    /// feature, then bundles neither it nor what only it imports. See "Pages of a build" in the
    /// README.
    #[must_use]
    pub fn with_page_modules(mut self) -> Self {
        self.page_modules.enabled = true;
        self
    }

    /// A page component the application renders without a `#[derive(Page)]`, such as the error
    /// page of its Inertia middleware: it gets a loader in `wayfinder/page-modules.ts`, and no
    /// props type. As only that file has a use for it, it switches
    /// [`with_page_modules`](Self::with_page_modules) on.
    #[must_use]
    pub fn with_page_without_props(mut self, component: impl Into<String>) -> Self {
        self.page_modules.without_props.push(component.into());
        self.with_page_modules()
    }

    /// The name [`with_page_modules`](Self::with_page_modules) had before 0.3.5.
    #[deprecated(
        since = "0.3.5",
        note = "use `with_page_modules`, which says that it switches writing on"
    )]
    #[must_use]
    pub fn page_modules(self) -> Self {
        self.with_page_modules()
    }

    /// The name [`with_page_without_props`](Self::with_page_without_props) had before 0.3.5.
    #[deprecated(
        since = "0.3.5",
        note = "use `with_page_without_props`, which says that it adds a page and switches `page-modules.ts` on"
    )]
    #[must_use]
    pub fn page(self, component: impl Into<String>) -> Self {
        self.with_page_without_props(component)
    }
}

/// Left out in every application: the framework's handlers and the developer tools'.
const ALWAYS_EXCEPT: [&str; 2] = ["laravel", "laravel_rust_devtools"];

/// The modules and handlers the command leaves out: [`ALWAYS_EXCEPT`], then the application's.
#[derive(Debug)]
pub(crate) struct Except {
    chosen: Vec<String>,
}

impl Except {
    pub(crate) fn new(chosen: Vec<String>) -> Self {
        Self { chosen }
    }

    pub(crate) fn contains(&self, handler: &str) -> bool {
        ALWAYS_EXCEPT
            .into_iter()
            .chain(self.chosen.iter().map(String::as_str))
            .any(|module| leaves_out(module, handler))
    }

    /// Every module and handler left out, for the command's summary.
    pub(crate) fn all(&self) -> Vec<&str> {
        ALWAYS_EXCEPT
            .into_iter()
            .chain(self.chosen.iter().map(String::as_str))
            .collect()
    }

    /// The application's entries that leave out none of these handlers.
    pub(crate) fn unmatched<'a>(&'a self, handlers: &[&str]) -> Vec<&'a str> {
        self.chosen
            .iter()
            .map(String::as_str)
            .filter(|module| !handlers.iter().any(|handler| leaves_out(module, handler)))
            .collect()
    }
}

/// Whether `module` is `handler` or one of the modules around it.
fn leaves_out(module: &str, handler: &str) -> bool {
    handler
        .strip_prefix(module)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

impl ServiceProvider for WayfinderServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(Except::new(self.except.clone()));
        app.instance(self.page_modules.clone());
        app.commands().add::<Generate>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_leaves_out_its_handlers_but_not_its_namesakes() {
        let except = Except::new(vec!["app::handlers::health::show".to_owned()]);

        assert!(except.contains("laravel::workflow::resume"));
        assert!(except.contains("laravel_rust_devtools::requests::index"));
        assert!(except.contains("app::handlers::health::show"));
        assert!(!except.contains("laravel_rust_permissions::roles::index"));
        assert!(!except.contains("app::handlers::health::show_all"));
    }

    #[test]
    fn an_entry_of_the_application_that_matches_no_handler_is_named() {
        let except = Except::new(vec![
            "app::handlers::internal".to_owned(),
            "app::handlers::intenral".to_owned(),
        ]);

        assert_eq!(
            except.unmatched(&["app::handlers::internal::show", "app::handlers::users::index"]),
            ["app::handlers::intenral"]
        );
        assert!(
            Except::new(Vec::new()).unmatched(&[]).is_empty(),
            "the defaults are never reported"
        );
    }
}
