import { describe, expect, it, vi } from 'vitest';

vi.mock('@inertiajs/vue3', () => ({
    usePage: () => ({
        url: '/users/5?tab=posts',
        props: { ziggy: { routes: { 'users.show': { uris: ['/users/{user}'], methods: ['GET'] } } } },
    }),
}));

describe('inertia route', () => {
    it('reads the routes from the ziggy page prop', async () => {
        const { route } = await import('./inertia-vue.js');

        expect(route('users.show', { user: 5 })).toBe('/users/5');
    });

    it('knows the current route from the page url', async () => {
        const { route } = await import('./inertia-vue.js');

        expect(route().current()).toBe('users.show');
        expect(route().current('users.*', { user: 5 })).toBe(true);
    });

    it('takes options', async () => {
        const { createInertiaRoute } = await import('./inertia-vue.js');
        const route = createInertiaRoute({ defaults: () => ({ user: 9 }) });

        expect(route('users.show')).toBe('/users/9');
    });
});
