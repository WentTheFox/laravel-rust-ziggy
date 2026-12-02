import { createRoute } from '@went.tf/laravel-rust-ziggy';

// Without a registered declaration every name and any parameters are accepted
const route = createRoute(() => ({ routes: {} }));

route('anything');
route('anything', { id: 1, tab: 'x', tags: ['a'] });
