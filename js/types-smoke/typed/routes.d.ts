// What `Routes::declaration()` writes
import '@went.tf/laravel-rust-ziggy';

declare module '@went.tf/laravel-rust-ziggy' {
    interface Register {
        routes: {
            'home.show': Record<never, never>;
            'users.show': { user: string | number };
            'pages.legal': Record<never, never> | { language: string | number };
            'archive.index': { year?: string | number };
        };
    }
}
