import { describe, expect, it, vi } from 'vitest';

vi.mock('@inertiajs/vue3', () => ({
    usePage: () => ({
        props: { ziggy: { routes: { 'users.show': { uris: ['/users/{user}'], methods: ['GET'] } } } },
    }),
}));

describe('inertia route', () => {
    it('reads the routes from the ziggy page prop', async () => {
        const { route } = await import('./inertia-vue.js');

        expect(route('users.show', { user: 5 })).toBe('/users/5');
    });
});
