import { describe, expect, it } from 'vitest';
import { createRoute, type RoutesSource } from './index.js';

const source: RoutesSource = {
    url: 'https://example.com',
    routes: {
        'home.show': { uris: ['/'], methods: ['GET', 'HEAD'] },
        'users.show': { uris: ['/users/{user}'], methods: ['GET', 'HEAD'] },
        'posts.show': { uris: ['/posts/{post:slug}'], methods: ['GET', 'HEAD'] },
        'pages.legal': { uris: ['/legal', '/{language}/legal'], methods: ['GET', 'HEAD'] },
        'archive.index': { uris: ['/archive/{year?}/{month?}'], methods: ['GET', 'HEAD'] },
        'files.show': { uris: ['/files/{*path}'], methods: ['GET', 'HEAD'] },
    },
};
const route = createRoute(() => source);

describe('route', () => {
    it('builds a path without parameters', () => {
        expect(route('home.show')).toBe('/');
    });

    it('fills placeholders and encodes them', () => {
        expect(route('users.show', { user: 'a b/c' })).toBe('/users/a%20b%2Fc');
        expect(route('users.show', { user: 7 })).toBe('/users/7');
    });

    it('names a placeholder with a custom field by its parameter', () => {
        expect(route('posts.show', { post: 'hello' })).toBe('/posts/hello');
    });

    it('puts what is not a placeholder in the query string', () => {
        expect(route('users.show', { user: 1, tab: 'a b', page: 2 })).toBe('/users/1?tab=a+b&page=2');
        expect(route('home.show', { tags: ['x', 'y'], skipped: null, empty: '', missing: undefined })).toBe('/?tags%5B%5D=x&tags%5B%5D=y');
    });

    it('uses the URI that the parameters satisfy', () => {
        expect(route('pages.legal')).toBe('/legal');
        expect(route('pages.legal', { language: 'de' })).toBe('/de/legal');
    });

    it('leaves out unfilled optional placeholders and their slashes', () => {
        expect(route('archive.index')).toBe('/archive');
        expect(route('archive.index', { year: 2026 })).toBe('/archive/2026');
        expect(route('archive.index', { year: 2026, month: 10 })).toBe('/archive/2026/10');
    });

    it('keeps the slashes of a wildcard', () => {
        expect(route('files.show', { path: 'a b/c/d.txt' })).toBe('/files/a%20b/c/d.txt');
    });

    it('can put the application url in front', () => {
        expect(route('users.show', { user: 1 }, true)).toBe('https://example.com/users/1');
        expect(createRoute(() => ({ routes: source.routes }))('home.show', {}, true)).toBe('/');
    });

    it('fails on an unknown route', () => {
        expect(() => route('nope')).toThrow("route 'nope' does not exist");
    });

    it('names what a missing parameter was for', () => {
        expect(() => route('users.show')).toThrow("route 'users.show' is missing parameters: /users/{user} needs user");
    });

    it('reads the source each time it is called', () => {
        let current: RoutesSource = { routes: { a: { uris: ['/one'], methods: ['GET'] } } };
        const live = createRoute(() => current);

        expect(live('a')).toBe('/one');
        current = { routes: { a: { uris: ['/two'], methods: ['GET'] } } };
        expect(live('a')).toBe('/two');
    });
});
