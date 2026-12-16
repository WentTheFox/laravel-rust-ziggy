# @went.tf/laravel-rust-ziggy

The frontend half of [laravel-rust-ziggy](https://github.com/WentTheFox/laravel-rust-ziggy): a `route()` helper that builds
URLs from the named routes of a Laravel for Rust app. How routes are named, getting them out of the app and generating their
TypeScript declaration are documented in the [main README](https://github.com/WentTheFox/laravel-rust-ziggy#readme).
ESM only; tested on Node 24.x and 26.x.

```sh
pnpm add @went.tf/laravel-rust-ziggy
```

## Routes shared as a prop

With Inertia and Vue, `route` reads the `ziggy` page prop:

```ts
import { route } from '@went.tf/laravel-rust-ziggy/inertia/vue';

route('users.show', { user: 7 }); // /users/7
route('users.show', { user: 7, tab: 'posts' }); // /users/7?tab=posts
route('users.show', { user: 7 }, true); // https://example.com/users/7
```

## Generated routes

With the routes generated into a file, or outside Inertia, `createRoute` builds the same function around any source:

```ts
import { createRoute } from '@went.tf/laravel-rust-ziggy';
import routes from '@/ziggy/routes.json';

export const route = createRoute(() => ({ url: usePage().props.appUrl, routes: routes.routes }));
```

## Parameters

- Parameters that fill a placeholder (`{user}`, `{year?}`, `{post:slug}`, `{*path}`) go in the path; every other key becomes the
  query string.
- A name with several URIs uses the one the parameters satisfy: `route('pages.legal')` is `/legal` and
  `route('pages.legal', { language: 'de' })` is `/de/legal`.
- A missing required parameter or an unknown name throws, naming the route.

## Credits

The `route()` helper is modelled on [`ziggy-js`](https://www.npmjs.com/package/ziggy-js), the JavaScript half of
[Ziggy](https://github.com/tighten/ziggy) by [Tighten](https://tighten.com) and contributors (MIT).
