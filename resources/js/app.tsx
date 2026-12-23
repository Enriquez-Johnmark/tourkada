import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { forgetKeptPages } from '@/lib/kept-pages';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'var(--primary)',
    },
});

// Whoever sees a page without being signed in is somebody else, or signed out somewhere...
router.on('navigate', (event) => {
    if (event.detail.page.props.auth === null) {
        void forgetKeptPages();
    }
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
