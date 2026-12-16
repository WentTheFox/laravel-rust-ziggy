# @went.tf/laravel-rust-ziggy

The frontend half of [laravel-rust-ziggy](https://github.com/WentTheFox/laravel-rust-ziggy): a `route()` helper that builds
URLs from the named routes of a Laravel for Rust app. How routes are named, getting them out of the app and generating their
TypeScript declaration are documented in the [main README](https://github.com/WentTheFox/laravel-rust-ziggy#readme).
ESM only; tested on Node 24.x and 26.x.

```sh
pnpm add @went.tf/laravel-rust-ziggy
```

## Where the routes come from

`createRoute` builds `route()` around any source of the routes. With the file that `laravel ziggy:generate` writes:

```ts
import { createRoute } from '@went.tf/laravel-rust-ziggy';
import routes from '@/ziggy/routes.json';

export const route = createRoute(() => ({ url: usePage().props.appUrl, routes: routes.routes }));
```

With `{{ ziggy_routes() }}` in the root template, the source is `() => window.Ziggy`. And if the server shares the routes as an
Inertia page prop called `ziggy`, the Vue adapter is already bound to it:

```ts
import { route } from '@went.tf/laravel-rust-ziggy/inertia/vue';
```

## Building URLs

```ts
route('users.show', { user: 7 }); // /users/7
route('users.show', { user: 7, tab: 'posts' }); // /users/7?tab=posts
route('users.show', { user: 7 }, true); // https://example.com/users/7
```

- Parameters that fill a placeholder (`{user}`, `{year?}`, `{post:slug}`, `{*path}`) go in the path; every other key becomes the
  query string.
- A name with several URIs uses the one the parameters satisfy: `route('pages.legal')` is `/legal` and
  `route('pages.legal', { language: 'de' })` is `/de/legal`.
- A missing required parameter or an unknown name throws, naming the route.

## Default parameters

Like `URL::defaults()`, for a parameter that nearly every link has:

```ts
const route = createRoute(source, { defaults: () => ({ language: currentLanguage() }) });

route('pages.legal'); // /de/legal
route('pages.legal', { language: 'fr' }); // /fr/legal
route('pages.legal', { language: null }); // /legal
```

The Inertia adapter takes the same options through `createInertiaRoute({ defaults })`.

## The current route

`route()` without arguments answers questions about where you are:

```ts
route().current(); // 'settings.profile'
route().current('settings.*'); // true
route().current('users.show', { user: 7 }); // true on /users/7
route().has('users.show'); // true
```

It matches against the browser's location, the Inertia page's URL with the Vue adapter (so it works during SSR), or whatever the
`location` option returns.

## Credits

The `route()` helper is modelled on [`ziggy-js`](https://www.npmjs.com/package/ziggy-js), the JavaScript half of
[Ziggy](https://github.com/tighten/ziggy) by [Tighten](https://tighten.com) and contributors (MIT).
