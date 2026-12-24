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

A handler registered on several URIs keeps all of them under one name.

## Rust

```toml
laravel-rust-ziggy = { version = "0.4", features = ["laravel"] }
```

Add the service provider in `src/app.rs`:

```rust
use laravel_rust_ziggy::laravel::ZiggyServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(ZiggyServiceProvider::new());
})
```

### Generating the routes

```sh
laravel ziggy:generate
```

writes `resources/js/ziggy/routes.json` and `resources/js/types/routes.d.ts`, the TypeScript declaration that makes `route()`
check names and parameters (include it in your `tsconfig.json`). Commit both, and run `laravel ziggy:generate --check` in CI to
fail when they are out of date. Nothing is shared per page, and server-side rendering needs nothing extra.

### Configuration

What `config/ziggy.php` does in Ziggy, the `Ziggy` config section does here. Patterns match route names, and `*` stands for any
characters:

```rust
use laravel_rust_ziggy::laravel::Ziggy;

.with_config(|config, _| {
    let ziggy = config.section_mut::<Ziggy>();
    ziggy.except = vec!["laravel.*".into(), "internal.*".into()];
    ziggy.groups.insert("public".into(), vec!["pages.*".into(), "posts.show".into()]);
    // `ziggy.only`, `ziggy.output` and `ziggy.types` are there too
})
```

### In templates

With the `minijinja` feature, `ziggy_routes()` is the `@routes` directive: it prints the routes as `window.Ziggy`. Give the
provider the generated file, so a deployed binary does not need it on disk:

```rust
ZiggyServiceProvider::new().with_routes(include_str!("../resources/js/ziggy/routes.json"))
```

```html
{{ ziggy_routes() }}
{{ ziggy_routes("public") }}
{{ ziggy_routes(nonce=csp_nonce()) }}
```

### Without the generated file

`Routes::from_table(app.routes())` is the same value in code, with `only`, `except`, `filter`, `with_url` and `declaration` to
shape it, for example to share it as an Inertia prop called `ziggy`. Without the `laravel` feature, `Routes::new` takes `Route`s
you build yourself.

## JavaScript

Installing the npm package and building URLs with `route()`, from a shared prop or from the generated file, is documented with
the package: [js/README.md](js/README.md).

## Releases

Conventional Commits drive [release-please](https://github.com/googleapis/release-please): the crate and the npm package
share one version and are published together by `release.yml` through trusted publishing.

## Credits

The idea, the name and the developer experience come from [Ziggy](https://github.com/tighten/ziggy) by
[Tighten](https://tighten.com) (Daniel Coulbourne, Jake Bathman, Matt Stauffer, Jacob Baker-Kretzmar and contributors), MIT
licensed. This is a separate implementation for Laravel for Rust and is not affiliated with or endorsed by Tighten. If you use
Laravel in PHP, use Ziggy.

## A note to the Laravel team

This is an independent community package, not affiliated with or endorsed by Laravel. If the Laravel maintainers would like
the `laravel-rust-ziggy` name on crates.io, for a first-party package or for anything else, I will gladly hand it over. Just
[open an issue](https://github.com/WentTheFox/laravel-rust-ziggy/issues).

## License

MIT
