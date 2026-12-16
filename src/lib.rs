//! Shares a Laravel for Rust application's routes with its JavaScript frontend, the way [Ziggy](https://github.com/tighten/ziggy)
//! does for Laravel.
//!
//! The framework identifies a route by the path of its handler, so that is what a route is called here:
//! `app::http::handlers::users::show` becomes `users.show`. Share [`Routes`] as an Inertia prop and pass the same value to
//! `@went.tf/laravel-rust-ziggy` on the frontend, which builds URLs from a name and its parameters.
//!
//! ```
//! use laravel_rust_ziggy::{Route, Routes};
//!
//! let routes = Routes::new([
//!     Route::new("app::http::handlers::users::show", "/users/{user}", ["GET", "HEAD"]),
//!     Route::new("app::http::handlers::pages::legal", "/legal", ["GET", "HEAD"]),
//!     Route::new("app::http::handlers::pages::legal", "/{language}/legal", ["GET", "HEAD"]),
//! ])
//! .with_url("https://example.com");
//!
//! assert_eq!(routes.get("users.show").unwrap().uris, ["/users/{user}"]);
//! // One name keeps every URI of its handler, and the frontend picks the one its parameters fit
//! assert_eq!(routes.get("pages.legal").unwrap().uris, ["/legal", "/{language}/legal"]);
//! ```

mod declaration;
mod name;
mod pattern;

#[cfg(feature = "laravel")]
pub mod laravel;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use declaration::Parameter;

/// What the frontend needs to build the URLs of a handler's routes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteEntry {
    /// The URI patterns of the handler's routes, in registration order: `/users/{user}`, `/archive/{year?}`, `/files/{*path}`.
    pub uris: Vec<String>,
    /// The HTTP methods, without duplicates, in the order they were registered.
    pub methods: Vec<String>,
}

/// One route as the framework lists it: the path of its handler, its URI and its methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub handler: String,
    pub uri: String,
    pub methods: Vec<String>,
}

impl Route {
    pub fn new<M: Into<String>>(
        handler: impl Into<String>,
        uri: impl Into<String>,
        methods: impl IntoIterator<Item = M>,
    ) -> Self {
        Self {
            handler: handler.into(),
            uri: uri.into(),
            methods: methods.into_iter().map(Into::into).collect(),
        }
    }
}

/// The named routes to share with the frontend. It serializes to the value `createRoute` expects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Routes {
    /// The application's URL, which `route(name, params, true)` puts in front of the path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub routes: BTreeMap<String, RouteEntry>,
}

impl Routes {
    /// Names the routes after their handlers and groups the routes of one handler under one name. Routes without a handler
    /// (the framework describes them as `view about` or `redirect ...`) and routes whose handler is a closure, which has no
    /// stable name, are left out.
    pub fn new(routes: impl IntoIterator<Item = Route>) -> Self {
        let routes: Vec<Route> = routes
            .into_iter()
            .filter(|route| {
                !route.handler.contains(char::is_whitespace)
                    && !route.handler.contains("{{closure}}")
            })
            .collect();
        let names = name::of_handlers(routes.iter().map(|route| route.handler.as_str()));
        let mut entries: BTreeMap<String, RouteEntry> = BTreeMap::new();

        for route in routes {
            let entry = entries
                .entry(names[&route.handler].clone())
                .or_insert_with(|| RouteEntry {
                    uris: Vec::new(),
                    methods: Vec::new(),
                });
            if !entry.uris.contains(&route.uri) {
                entry.uris.push(route.uri);
            }
            for method in route.methods {
                if !entry.methods.contains(&method) {
                    entry.methods.push(method);
                }
            }
        }

        Self {
            url: None,
            routes: entries,
        }
    }

    /// Sets the application's URL, such as `https://example.com`, without a trailing slash.
    #[must_use]
    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into().trim_end_matches('/').to_owned());
        self
    }

    /// Keeps the routes for which `keep` returns `true`, given a route's name. Use it to leave internal routes out of the page
    /// the browser receives.
    #[must_use]
    pub fn filter(mut self, mut keep: impl FnMut(&str) -> bool) -> Self {
        self.routes.retain(|name, _| keep(name));
        self
    }

    /// Keeps the routes whose name matches one of the patterns, where `*` stands for any characters: `users.*`, `*.show`. No
    /// patterns keep every route, like an unset `only` in Ziggy.
    #[must_use]
    pub fn only<P: AsRef<str>>(self, patterns: impl IntoIterator<Item = P>) -> Self {
        let patterns: Vec<P> = patterns.into_iter().collect();
        if patterns.is_empty() {
            return self;
        }

        self.filter(|name| pattern::matches_any(&patterns, name))
    }

    /// Leaves out the routes whose name matches one of the patterns.
    #[must_use]
    pub fn except<P: AsRef<str>>(self, patterns: impl IntoIterator<Item = P>) -> Self {
        let patterns: Vec<P> = patterns.into_iter().collect();

        self.filter(|name| !pattern::matches_any(&patterns, name))
    }

    pub fn get(&self, name: &str) -> Option<&RouteEntry> {
        self.routes.get(name)
    }

    /// The TypeScript declaration that makes `route()` check names and parameters: write it to a `.d.ts` file the frontend's
    /// `tsconfig.json` includes, and regenerate it when the routes change.
    pub fn declaration(&self) -> String {
        declaration::of(self)
    }
}

#[cfg(feature = "laravel")]
impl Routes {
    /// The routes of a running application, from `Application::routes()`.
    pub fn from_table(table: &::laravel::routing::RouteTable) -> Self {
        Self::new(table.iter().map(|info| Route {
            handler: info.handler.clone(),
            uri: info.uri.clone(),
            methods: info.methods.clone(),
        }))
    }
}
