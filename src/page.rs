//! The props of Inertia pages as Rust types: what a handler renders and what `wayfinder:generate`
//! writes as TypeScript.

use std::fmt;
use std::marker::PhantomData;

use laravel::inertia::{self, IntoProp, Prop};
use serde::Serialize;

/// The props of an Inertia page, one struct per page: `#[derive(Page)]` names the page's
/// component with `#[page("..")]`, and each field is a prop.
///
/// ```
/// use laravel::inertia::{self, Page};
/// use serde::Serialize;
/// use ts_rs::TS;
///
/// #[derive(Serialize, TS)]
/// struct ListedUser {
///     name: String,
///     email: String,
/// }
///
/// /// The users an administrator may edit.
/// #[derive(laravel_rust_wayfinder::Page)]
/// #[page("users/Index")]
/// struct Index {
///     users: Vec<ListedUser>,
///     /// Where the button for a new user leads.
///     create: String,
///     /// Only a super administrator sees the filter, so for everyone else it never comes.
///     #[page(omit_if_none)]
///     super_admins: Option<bool>,
/// }
///
/// async fn index() -> Page {
///     Index { users: Vec::new(), create: "/users/create".to_owned(), super_admins: None }.render()
/// }
///
/// assert_eq!(Index::COMPONENT, "users/Index");
/// ```
///
/// The derive gives the struct three things of its own, so there is no trait to import:
/// `COMPONENT`, the page's component; `into_props()`, the props as the page receives them; and
/// `render()`, which renders the page with them.
///
/// Every field's type implements [`Serialize`] and [`ts_rs::TS`], or is a [`Deferred`]. A field
/// marked `#[page(omit_if_none)]` is an `Option` that is left out of the props when it is `None`,
/// so TypeScript sees it as optional. Documentation comments carry over to TypeScript. A page
/// without props is a unit struct:
///
/// ```
/// use laravel::inertia::Page;
///
/// #[derive(laravel_rust_wayfinder::Page)]
/// #[page("Home")]
/// struct Home;
///
/// async fn show() -> Page {
///     Home.render()
/// }
/// ```
pub use laravel_rust_wayfinder_macros::Page;

/// The props every page receives, from the application's Inertia middleware:
/// `#[derive(SharedProps)]` gives the struct an `into_props()`, and `wayfinder:generate` writes
/// their type as `SharedData`. An application has at most one.
///
/// ```
/// use laravel::http::Request;
/// use laravel::inertia::{self, Props};
/// use laravel_rust_wayfinder::SharedProps;
///
/// #[derive(SharedProps)]
/// struct Shared {
///     name: String,
///     sidebar_open: bool,
/// }
///
/// struct HandleInertiaRequests;
///
/// impl inertia::Middleware for HandleInertiaRequests {
///     async fn share(&self, request: &Request) -> laravel::Result<Props> {
///         Ok(Shared {
///             name: laravel::config().app.name.clone(),
///             sidebar_open: request.cookie("sidebar_state").as_deref() != Some("false"),
///         }
///         .into_props())
///     }
/// }
/// ```
pub use laravel_rust_wayfinder_macros::SharedProps;

/// A type the props use, described to TypeScript: `#[typescript]` in place of
/// `#[derive(ts_rs::TS)]`, which also knows the framework's types that ts-rs doesn't.
///
/// ```
/// use laravel::numeric::Decimal;
/// use laravel::str::Uuid;
/// use laravel::time::Timestamp;
/// use laravel_rust_wayfinder::typescript;
/// use serde::Serialize;
/// use ts_rs::TS as _;
///
/// #[typescript]
/// #[derive(Serialize)]
/// struct ListedInvoice {
///     id: Uuid,
///     total: Decimal,
///     sent_at: Option<Timestamp>,
///     #[serde(with = "laravel::time::fmt::serde::timestamp::second::required")]
///     #[ts(type = "number")]
///     due_at: Timestamp,
/// }
///
/// assert_eq!(
///     ListedInvoice::decl(&Default::default()),
///     "type ListedInvoice = { id: string, total: string, sent_at: string | null, due_at: number, };",
/// );
/// ```
///
/// `laravel::time::Timestamp` and `laravel::numeric::Decimal` are sent as text, so TypeScript
/// sees them as `string`, also inside an `Option`, a `Vec` or a map. ts-rs has no `TS` for them
/// (it knows `jiff` 0.2, the framework uses `jiff` 1), and only ts-rs or the framework could add
/// one, so `#[typescript]` writes the field `#[ts(as = "String")]` for you. It knows them by name;
/// a type of your own called `Timestamp` or `Decimal` doesn't compile until you describe it
/// yourself, and neither does an alias such as `type When = Timestamp`, which hides the name.
/// A field that already says how it is written, with `#[ts(as = "..")]`,
/// `#[ts(type = "..")]`, `#[serde(with = "..")]` or `#[serde(serialize_with = "..")]`, is left as it
/// is: a timestamp sent as seconds, as above, is a number. `laravel::str::Uuid` has a `TS` of its
/// own, which is also a `string`.
///
/// Everything else is ts-rs's derive, which the application depends on as before: the `#[ts(..)]`
/// and serde attributes work as they do there. Don't derive `TS` next to it.
pub use laravel_rust_wayfinder_macros::typescript;

/// A prop the page fetches right after its first render, so a slow one doesn't hold up the page:
/// Inertia's [deferred props](https://inertiajs.com/deferred-props). The page sees it as optional,
/// since it is missing until it arrives.
///
/// ```
/// use laravel::inertia;
/// use laravel_rust_wayfinder::{Deferred, Page};
///
/// #[derive(Page)]
/// #[page("Dashboard")]
/// struct Dashboard {
///     greeting: String,
///     visits: Deferred<u64>,
/// }
///
/// async fn show() -> inertia::Page {
///     Dashboard {
///         greeting: "Hello".to_owned(),
///         visits: Deferred::new(async || Ok(42)),
///     }
///     .render()
/// }
/// ```
pub struct Deferred<T> {
    prop: Prop,
    loads: PhantomData<fn() -> T>,
}

impl<T: Serialize> Deferred<T> {
    /// A prop that `load` fetches in the `default` group, which Inertia requests together after
    /// the first render. When `load` fails, so does that request, unless the prop is
    /// [`rescue`](Self::rescue)d.
    pub fn new<F, Fut>(load: F) -> Self
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = laravel::Result<T>> + Send + 'static,
    {
        Self {
            prop: inertia::defer(load),
            loads: PhantomData,
        }
    }

    /// Fetch the prop with the others of `group`, in a request of their own, so a slow prop
    /// doesn't hold up the rest.
    #[must_use]
    pub fn group(self, group: impl Into<String>) -> Self {
        Self {
            prop: self.prop.group(group),
            loads: PhantomData,
        }
    }

    /// When loading fails, leave only this prop out, instead of failing every prop of its group.
    #[must_use]
    pub fn rescue(self) -> Self {
        Self {
            prop: self.prop.rescue(),
            loads: PhantomData,
        }
    }
}

impl<T> IntoProp for Deferred<T> {
    fn into_prop(self) -> Prop {
        self.prop
    }
}

impl<T> fmt::Debug for Deferred<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Deferred").field(&self.prop).finish()
    }
}
