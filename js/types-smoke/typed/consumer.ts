import { createRoute } from '@went.tf/laravel-rust-ziggy';

const route = createRoute(() => ({ routes: {} }));

route('home.show');
route('users.show', { user: 1 });
route('users.show', { user: 'a', tab: 'x' }, true);
route('pages.legal');
route('pages.legal', { language: 'de' });
route('archive.index');
route('archive.index', { year: 2026 });

// @ts-expect-error a name the server does not have
route('users.shwo', { user: 1 });
// @ts-expect-error a required parameter is missing
route('users.show');
// @ts-expect-error the parameter is the wrong type
route('users.show', { user: true });
