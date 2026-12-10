import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { registerServiceWorker } from './lib/pwa';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#2B4EFF',
    },
});

registerServiceWorker();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
