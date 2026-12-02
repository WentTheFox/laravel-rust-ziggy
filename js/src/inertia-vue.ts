import { usePage } from '@inertiajs/vue3';
import { createRoute, type RoutesSource } from './index.js';

/**
 * `route()` bound to the Inertia page prop `ziggy`, which the server shares from `Routes`:
 *
 *     props! { ziggy => Routes::from_table(app.routes()).with_url(app_url) }
 */
export const route = createRoute(() => usePage<{ ziggy: RoutesSource } & Record<string, unknown>>().props.ziggy);
