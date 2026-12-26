//! Which routes of the route table get an action, read from what `route:list` shows of them.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::str::FromStr;

use laravel::routing::RouteInfo;

use crate::provider::Except;

/// A handler the frontend can link to: its route's methods, URI and domain.
pub(crate) struct Action {
    pub(crate) handler: HandlerPath,
    /// The main method first.
    pub(crate) methods: Vec<Method>,
    pub(crate) uri: String,
    pub(crate) domain: Option<Domain>,
    pub(crate) segments: Vec<Segment>,
}

impl Action {
    /// The parameters to fill, in the order the framework fills them: the domain's, then the URI's.
    pub(crate) fn parameters(&self) -> Vec<&Parameter> {
        let domain = self
            .domain
            .iter()
            .flat_map(|domain| &domain.labels)
            .filter_map(|label| match label {
                Label::Text(_) => None,
                Label::Parameter(parameter) => Some(parameter),
            });
        let uri = self.segments.iter().filter_map(|segment| segment.parameter.as_ref());
        domain.chain(uri).collect()
    }
}

/// A handler that is a function in a module, such as `app::http::handlers::users::show`.
pub(crate) struct HandlerPath {
    /// Such as `["app", "http", "handlers", "users"]`.
    pub(crate) module: Vec<String>,
    /// Such as `show`.
    pub(crate) function: String,
}

/// Why a route's handler isn't a path to a function.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum NotAPath {
    /// A generic handler, such as `serve<app::Tools>`, has no single function to import.
    Generic,
    /// A closure's `{{closure}}`, or what a route without a handler shows instead, such as
    /// `view about` or `redirect 302 → /users`.
    NoHandler,
}

impl FromStr for HandlerPath {
    type Err = NotAPath;

    /// Rust's identifiers may be Unicode, as `grüße`: every one is a JavaScript identifier too.
    fn from_str(handler: &str) -> Result<Self, NotAPath> {
        if handler.contains('<') {
            return Err(NotAPath::Generic);
        }
        let Some((module, function)) = handler.rsplit_once("::") else {
            return Err(NotAPath::NoHandler);
        };
        let module: Vec<&str> = module.split("::").collect();
        if !module.iter().chain([&function]).all(|segment| is_identifier(segment)) {
            return Err(NotAPath::NoHandler);
        }
        Ok(Self {
            module: module.into_iter().map(str::to_owned).collect(),
            function: function.to_owned(),
        })
    }
}

/// Whether a segment of a path is a Rust identifier, as `type_name` shows it: Unicode's XID, as
/// Rust's identifiers are, and every one of them is a JavaScript identifier too.
fn is_identifier(segment: &str) -> bool {
    let mut characters = segment.chars();
    characters
        .next()
        .is_some_and(|first| unicode_ident::is_xid_start(first) || first == '_')
        && characters.all(unicode_ident::is_xid_continue)
}

impl fmt::Display for HandlerPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}::{}", self.module.join("::"), self.function)
    }
}

/// A method a browser can send, which an action calls in lowercase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
    Options,
}

impl Method {
    /// A method as the route table shows it, such as `GET`; `None` for one a browser can't send.
    fn parse(registered: &str) -> Option<Self> {
        Some(match registered {
            "GET" => Self::Get,
            "HEAD" => Self::Head,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "PATCH" => Self::Patch,
            "DELETE" => Self::Delete,
            "OPTIONS" => Self::Options,
            _ => return None,
        })
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Head => "head",
            Self::Post => "post",
            Self::Put => "put",
            Self::Patch => "patch",
            Self::Delete => "delete",
            Self::Options => "options",
        }
    }
}

/// Whether a route answers every method, as the route table shows a fallback's.
fn answers_every_method(route: &RouteInfo) -> bool {
    route.methods.iter().any(|method| method == "ANY")
}

/// A route's domain pattern, such as `{team}.example.com`.
pub(crate) struct Domain {
    pub(crate) pattern: String,
    pub(crate) labels: Vec<Label>,
}

/// A label of a domain: text, or a parameter that fills the whole label.
pub(crate) enum Label {
    Text(String),
    Parameter(Parameter),
}

/// A segment of a URI: static text, already percent-encoded, then perhaps a parameter, as in
/// `post-{id}`.
pub(crate) struct Segment {
    pub(crate) text: String,
    pub(crate) parameter: Option<Parameter>,
}

/// A parameter: `{name}`, the optional `{name?}`, or the wildcard `{*name}` that keeps its
/// slashes. `{post:slug}` is the parameter `post`.
pub(crate) struct Parameter {
    pub(crate) name: String,
    pub(crate) optional: bool,
    pub(crate) wildcard: bool,
}

/// The actions, and what became of the other routes.
pub(crate) struct Selection {
    pub(crate) actions: Vec<Action>,
    /// What the developer should fix.
    pub(crate) warnings: Vec<Warning>,
    /// Routes that get no action by design.
    pub(crate) left_out: Vec<LeftOut>,
}

/// Something the developer should fix, mostly a handler that can't get an action.
pub(crate) enum Warning {
    /// An entry of `except`, perhaps misspelled.
    ExceptMatchesNothing(String),
    /// A handler with more than one URI, which `route!` can't link to either.
    MoreThanOneRoute { handler: String, destinations: Vec<String> },
    /// A handler whose route answers only methods such as `TRACE`.
    NoBrowserMethod(String),
    /// Handlers whose names are the same in camelCase, such as `show_user` and `showUser`.
    SharedName { handlers: Vec<String>, export: String },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExceptMatchesNothing(module) => {
                write!(f, "`{module}` in `except` matches no handler: is it misspelled?")
            }
            Self::MoreThanOneRoute { handler, destinations } => write!(
                f,
                "`{handler}` handles more than one route ({}), so it has no action: give each its own handler, \
                 or make the others redirects with `route.redirect(..)`.",
                destinations.join(", ")
            ),
            Self::NoBrowserMethod(handler) => write!(
                f,
                "`{handler}` answers only methods a browser can't send, so it has no action."
            ),
            Self::SharedName { handlers, export } => {
                let handlers: Vec<String> = handlers.iter().map(|handler| format!("`{handler}`")).collect();
                write!(
                    f,
                    "{} share the TypeScript name `{export}`, so none of them has an action: rename one of them.",
                    handlers.join(" and ")
                )
            }
        }
    }
}

/// Routes that get no action by design, and why.
pub(crate) enum LeftOut {
    /// Closures, redirects, views and Inertia pages.
    WithoutHandler(usize),
    /// Handlers in the modules of `except`, which the summary names.
    Excepted { routes: usize, except: Vec<String> },
    /// Generic handlers, which have no single function to import, by how many routes and the first of them: an
    /// application with packages has dozens, so one line names them.
    Generic { routes: usize, first: String },
    /// A route that answers every method, as a fallback does.
    AnswersEveryMethod(String),
}

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WithoutHandler(routes) => write!(
                f,
                "{} without a handler (closures, redirects, views)",
                crate::counted(*routes, "route")
            ),
            Self::Excepted { routes, except } => write!(
                f,
                "{} of handlers in `except` ({})",
                crate::counted(*routes, "route"),
                except.join(", ")
            ),
            Self::Generic { routes, first } => write!(
                f,
                "{} of generic handlers, such as `{first}`: a generic handler has no function to import",
                crate::counted(*routes, "route")
            ),
            Self::AnswersEveryMethod(handler) => write!(f, "`{handler}`: answers every method, as a fallback does"),
        }
    }
}

/// Choose the routes that get an action.
///
/// Left out: routes without a handler to import (closures, redirects, views, Inertia pages),
/// generic handlers, handlers in `except`, and routes that answer every method, as fallbacks do.
/// A handler with more than one URI gets no action either, as the framework's `route!` can't
/// link to it.
pub(crate) fn select<'a>(routes: impl IntoIterator<Item = &'a RouteInfo>, except: &Except) -> Selection {
    let routes: Vec<&RouteInfo> = routes.into_iter().collect();
    let mut by_handler: BTreeMap<&str, (HandlerPath, Vec<&RouteInfo>)> = BTreeMap::new();
    let mut without_handler = 0;
    let mut excepted = 0;
    let mut generic: Vec<&str> = Vec::new();
    let mut every_method = Vec::new();

    for &route in &routes {
        match route.handler.parse::<HandlerPath>() {
            Err(NotAPath::NoHandler) => without_handler += 1,
            Err(NotAPath::Generic) => generic.push(&route.handler),
            Ok(_) if except.contains(&route.handler) => excepted += 1,
            Ok(_) if answers_every_method(route) => {
                every_method.push(LeftOut::AnswersEveryMethod(route.handler.clone()));
            }
            Ok(handler) => by_handler
                .entry(&route.handler)
                .or_insert((handler, Vec::new()))
                .1
                .push(route),
        }
    }

    let mut left_out = Vec::new();
    if without_handler > 0 {
        left_out.push(LeftOut::WithoutHandler(without_handler));
    }
    if excepted > 0 {
        left_out.push(LeftOut::Excepted {
            routes: excepted,
            except: except.all().into_iter().map(str::to_owned).collect(),
        });
    }
    if let Some(first) = generic.first() {
        left_out.push(LeftOut::Generic {
            routes: generic.len(),
            first: (*first).to_owned(),
        });
    }
    left_out.extend(every_method);

    let handlers: Vec<&str> = routes.iter().map(|route| route.handler.as_str()).collect();
    let mut warnings: Vec<Warning> = except
        .unmatched(&handlers)
        .into_iter()
        .map(|module| Warning::ExceptMatchesNothing(module.to_owned()))
        .collect();

    let mut actions = Vec::new();
    for (handler, routes) in by_handler.into_values() {
        match action(handler, &routes) {
            Ok(action) => actions.push(action),
            Err(warning) => warnings.push(warning),
        }
    }

    Selection {
        actions,
        warnings,
        left_out,
    }
}

fn action(handler: HandlerPath, routes: &[&RouteInfo]) -> Result<Action, Warning> {
    let mut destinations: Vec<String> = routes
        .iter()
        .map(|route| format!("{}{}", route.domain.as_deref().unwrap_or_default(), route.uri))
        .collect();
    destinations.sort_unstable();
    destinations.dedup();
    if destinations.len() > 1 {
        return Err(Warning::MoreThanOneRoute {
            handler: handler.to_string(),
            destinations,
        });
    }
    let Some(route) = routes.first() else {
        return Err(Warning::NoBrowserMethod(handler.to_string()));
    };

    let methods = methods(routes.iter().flat_map(|route| &route.methods));
    if methods.is_empty() {
        return Err(Warning::NoBrowserMethod(handler.to_string()));
    }

    Ok(Action {
        handler,
        methods,
        uri: route.uri.clone(),
        domain: route.domain.as_deref().map(Domain::parse),
        segments: route
            .uri
            .split('/')
            .filter(|segment| !segment.is_empty())
            .map(Segment::parse)
            .collect(),
    })
}

/// The methods a browser can send, the main one first: the first other than `HEAD`.
fn methods<'a>(registered: impl Iterator<Item = &'a String>) -> Vec<Method> {
    let mut methods: Vec<Method> = Vec::new();
    for method in registered.filter_map(|method| Method::parse(method)) {
        if !methods.contains(&method) {
            methods.push(method);
        }
    }
    if let Some(main) = methods.iter().position(|method| *method != Method::Head) {
        let main = methods.remove(main);
        methods.insert(0, main);
    }
    methods
}

impl Domain {
    fn parse(pattern: &str) -> Self {
        let labels = pattern
            .split('.')
            .map(
                |label| match label.strip_prefix('{').and_then(|label| label.strip_suffix('}')) {
                    Some(name) => Label::Parameter(Parameter::parse(name)),
                    None => Label::Text(label.to_owned()),
                },
            )
            .collect();
        Self {
            pattern: pattern.to_owned(),
            labels,
        }
    }
}

impl Segment {
    /// Parse a segment as the framework does: `{{` and `}}` are literal braces, and a parameter
    /// ends the segment.
    fn parse(segment: &str) -> Self {
        let mut text = String::new();
        let mut characters = segment.char_indices().peekable();
        while let Some((index, character)) = characters.next() {
            match character {
                '{' | '}' if characters.next_if(|(_, next)| *next == character).is_some() => text.push(character),
                '{' => {
                    return Self {
                        text: encode_text(&text),
                        parameter: segment[index + 1..].strip_suffix('}').map(Parameter::parse),
                    };
                }
                _ => text.push(character),
            }
        }
        Self {
            text: encode_text(&text),
            parameter: None,
        }
    }
}

impl Parameter {
    fn parse(placeholder: &str) -> Self {
        let (name, optional) = placeholder
            .strip_suffix('?')
            .map_or((placeholder, false), |name| (name, true));
        let (name, wildcard) = name.strip_prefix('*').map_or((name, false), |name| (name, true));
        let name = name.split_once(':').map_or(name, |(name, _field)| name);
        Self {
            name: name.to_owned(),
            optional,
            wildcard,
        }
    }
}

/// Percent-encode a route's static text as the framework does in a URL: control characters,
/// spaces, non-ASCII, quotes, backticks and `#<>?^{}`, with uppercase hex digits.
fn encode_text(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        let needs_encoding = byte <= b' '
            || byte >= 0x7F
            || matches!(byte, b'"' | b'#' | b'<' | b'>' | b'?' | b'^' | b'`' | b'{' | b'}');
        if needs_encoding {
            let _ = write!(encoded, "%{byte:02X}");
        } else {
            encoded.push(char::from(byte));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_functions_in_modules_are_paths() {
        let path = "app::http::handlers::users::show".parse::<HandlerPath>().unwrap();
        assert_eq!(
            (path.module.join("/"), path.function.as_str()),
            ("app/http/handlers/users".to_owned(), "show")
        );
        assert_eq!(path.to_string(), "app::http::handlers::users::show");

        let not_a_path = |handler: &str| handler.parse::<HandlerPath>().err();
        assert_eq!(
            not_a_path("app::routes::web::routes::{{closure}}"),
            Some(NotAPath::NoHandler)
        );
        assert_eq!(
            not_a_path("laravel_rust_mcp::serve<app::Tools>"),
            Some(NotAPath::Generic)
        );
        assert_eq!(not_a_path("view about"), Some(NotAPath::NoHandler));
        assert_eq!(not_a_path("redirect 302 → /users"), Some(NotAPath::NoHandler));
        assert_eq!(not_a_path("inertia Users/Index"), Some(NotAPath::NoHandler));
        assert_eq!(not_a_path("show"), Some(NotAPath::NoHandler));
    }

    #[test]
    fn a_handler_with_a_unicode_name_is_a_path() {
        let path = "app::grüße::zurück".parse::<HandlerPath>().unwrap();
        assert_eq!(
            (path.module, path.function),
            (vec!["app".to_owned(), "grüße".to_owned()], "zurück".to_owned())
        );
        // A virama, a combining mark and a middle dot: in XID, but not alphanumeric.
        for handler in ["app::नमस्ते::दिखाओ", "app::marks::foo_\u{301}bar", "app::dots::a\u{b7}b"]
        {
            assert!(handler.parse::<HandlerPath>().is_ok(), "{handler}");
        }
    }

    #[test]
    fn the_main_method_comes_first() {
        let methods = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            super::methods(names.iter())
        };

        assert_eq!(methods(&["GET", "HEAD"]), [Method::Get, Method::Head]);
        assert_eq!(methods(&["HEAD", "GET"]), [Method::Get, Method::Head]);
        assert_eq!(methods(&["PUT", "PATCH"]), [Method::Put, Method::Patch]);
        assert_eq!(methods(&["TRACE"]), []);
    }

    #[test]
    fn segments_are_parsed_as_the_framework_parses_them() {
        let segment = Segment::parse("{*path?}");
        let parameter = segment.parameter.unwrap();
        assert_eq!((segment.text.as_str(), parameter.name.as_str()), ("", "path"));
        assert!(parameter.optional && parameter.wildcard);

        let segment = Segment::parse("user-{id}");
        assert_eq!(segment.text, "user-");
        assert_eq!(segment.parameter.unwrap().name, "id");

        assert_eq!(Segment::parse("{post:slug}").parameter.unwrap().name, "post");

        let literal = Segment::parse("{{literal}}");
        assert_eq!(literal.text, "%7Bliteral%7D");
        assert!(literal.parameter.is_none());
    }

    #[test]
    fn static_text_is_encoded_as_the_framework_encodes_it() {
        assert_eq!(encode_text("café menu"), "caf%C3%A9%20menu");
        assert_eq!(encode_text("a-b.c_d~e!$&'()*+,;=:@"), "a-b.c_d~e!$&'()*+,;=:@");
        assert_eq!(encode_text("\"#<>?^`{}"), "%22%23%3C%3E%3F%5E%60%7B%7D");
        assert_eq!(encode_text("tab\there"), "tab%09here");
    }
}
