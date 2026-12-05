//! The props of Inertia pages as Rust types: what a handler renders and what `wayfinder:generate`
//! writes as TypeScript.

use std::fmt;
use std::marker::PhantomData;

use laravel::inertia::{self, IntoProp, Prop, Props};
use serde::Serialize;

/// An Inertia page and its props, one struct per page. Derive it with `#[derive(Page)]` and name
/// the page's component with `#[page("..")]`; each field is a prop.
///
/// ```
/// use laravel::inertia;
/// use laravel_rust_wayfinder::Page;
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
/// #[derive(Page)]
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
/// async fn index() -> inertia::Page {
///     Index { users: Vec::new(), create: "/users/create".to_owned(), super_admins: None }.render()
/// }
/// ```
///
/// Every field's type implements [`Serialize`] and [`ts_rs::TS`], or is a [`Deferred`]. A field
/// marked `#[page(omit_if_none)]` is an `Option` that is left out of the props when it is `None`,
/// so TypeScript sees it as optional. Documentation comments carry over to TypeScript.
pub trait Page: Sized {
    /// The page's component, as Inertia resolves it, such as `users/Index`.
    const COMPONENT: &'static str;

    /// The props, as the page receives them.
    fn into_props(self) -> Props;

    /// Render the page with these props.
    fn render(self) -> inertia::Page {
        inertia::render(Self::COMPONENT, self.into_props())
    }
}

/// The props every page receives, from the application's Inertia middleware. Derive it with
/// `#[derive(SharedProps)]`; `wayfinder:generate` writes their type as `SharedData`. An application
/// has at most one.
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
pub trait SharedProps {
    /// The props, as every page receives them.
    fn into_props(self) -> Props;
}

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
