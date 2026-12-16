import { usePage } from '@inertiajs/vue3';
import { createRoute, type RouteFunction, type RouteOptions, type RoutesSource } from './index.js';

type ZiggyPage = { ziggy: RoutesSource } & Record<string, unknown>;

/**
 * `route()` bound to the Inertia page: routes from the page prop `ziggy`, and `route().current()` from the page's URL, which
 * also works during server-side rendering. Pass options for default parameters:
 *
 *     export const route = createInertiaRoute({ defaults: () => ({ language: usePage().props.language }) });
 */
export function createInertiaRoute(options: RouteOptions = {}): RouteFunction {
    return createRoute(() => usePage<ZiggyPage>().props.ziggy, { location: () => usePage().url, ...options });
}

/** `route()` without options; see {@link createInertiaRoute}. */
export const route = createInertiaRoute();
