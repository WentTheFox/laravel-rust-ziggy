# laravel-rust-ziggy

[![crates.io](https://img.shields.io/crates/v/laravel-rust-ziggy?logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-ziggy)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-ziggy?logo=docs.rs&label=docs.rs)](https://docs.rs/laravel-rust-ziggy)
[![npm](https://img.shields.io/npm/v/%40went.tf%2Flaravel-rust-ziggy?logo=npm&label=npm)](https://www.npmjs.com/package/@went.tf/laravel-rust-ziggy)
[![CI](https://img.shields.io/github/actions/workflow/status/WentTheFox/laravel-rust-ziggy/ci.yml?branch=main&label=CI)](https://github.com/WentTheFox/laravel-rust-ziggy/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/laravel-rust-ziggy?label=MSRV)](https://crates.io/crates/laravel-rust-ziggy)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-ziggy)](LICENSE)

Share a [Laravel for Rust](https://laravel.com/docs/rust) application's routes with its JavaScript frontend, like
[Ziggy](https://github.com/tighten/ziggy) does for Laravel. The frontend builds URLs from a route's name and its
parameters, and with the generated declaration a wrong name or a missing parameter fails the type check.

- the crate `laravel-rust-ziggy` turns the application's route table into named routes
- the npm package `@went.tf/laravel-rust-ziggy` is the `route()` helper (core, and an Inertia adapter for Vue)

## Names

The framework identifies a route by the path of its handler, so that is what a route is called: the part below the `handlers`
module, with dots. `app::http::handlers::users::show` is `users.show`. Handlers that are closures have no stable name and
are left out, as are routes that are a view or a redirect.

A handler registered on several URIs keeps all of them under one name, and `route()` uses the one the parameters satisfy:

```rust
route.get("/legal", pages::legal);
route.get("/{language}/legal", pages::legal);
```

```ts
route('pages.legal'); // /legal
route('pages.legal', { language: 'de' }); // /de/legal
```

## Rust

```toml
laravel-rust-ziggy = { version = "0.1", features = ["laravel"] }
```

`Routes::from_table(app.routes())` takes the route table of an `Application`. The framework only hands that out from the
application itself (`Application::routes()`), not from inside a request, so there are two ways to get the routes to the
browser.

**Generate them** (what [SledgeHammerTime](https://github.com/WentTheFox/SledgeHammerTime) does): a test builds the routes from
the application, and compares them with a committed JSON file, or rewrites it when you ask. Nothing is shared per page, and
server-side rendering needs nothing extra.

```rust
use laravel_rust_ziggy::Routes;

fn shared_routes(app: &Application) -> Routes {
    // Leave out what the browser has no use for, such as the framework's own routes
    Routes::from_table(app.routes()).filter(|name| !name.starts_with("laravel."))
}

#[laravel::test]
async fn the_routes_are_up_to_date(app: Application) {
    let json = serde_json::to_string_pretty(&shared_routes(&app)).unwrap() + "\n";
    // compare with resources/js/ziggy/routes.json, or write it when UPDATE_ZIGGY is set
}
```

```ts
import { createRoute } from '@went.tf/laravel-rust-ziggy';
import routes from '@/ziggy/routes.json';

export const route = createRoute(() => ({ url: usePage().props.appUrl, routes: routes.routes }));
```

**Share them as a prop:** keep the `Routes` value somewhere you can reach it from a request (a `OnceLock` filled when the
application starts, say) and share it as `ziggy`, which is the prop `@went.tf/laravel-rust-ziggy/inertia/vue` reads. Every
page then carries the routes.

(Without the `laravel` feature, `Routes::new` takes `Route`s you build yourself.)

### Typed names and parameters

`Routes::declaration()` returns a TypeScript declaration. Write it to a file your `tsconfig.json` includes (a console command or
a test that compares it to the committed file works well) and regenerate it when the routes change:

```rust
std::fs::write("resources/js/types/routes.d.ts", routes.declaration())?;
```

## JavaScript

```sh
pnpm add @went.tf/laravel-rust-ziggy
```

With Inertia and Vue, `route` reads the `ziggy` page prop:

```ts
import { route } from '@went.tf/laravel-rust-ziggy/inertia/vue';

route('users.show', { user: 7 }); // /users/7
route('users.show', { user: 7, tab: 'posts' }); // /users/7?tab=posts
route('users.show', { user: 7 }, true); // https://example.com/users/7
```

- Parameters that fill a placeholder (`{user}`, `{year?}`, `{post:slug}`, `{*path}`) go in the path; every other key becomes the
  query string.
- A missing required parameter or an unknown name throws, naming the route.
- Outside Inertia, `createRoute(() => source)` builds the same function around any source of the shared value.

## Releases

Conventional Commits drive [release-please](https://github.com/googleapis/release-please): the crate and the npm package
share one version and are published together by `release.yml` through trusted publishing.

## License

MIT
