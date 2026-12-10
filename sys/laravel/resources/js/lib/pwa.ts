/** Service worker registration and the "new version" prompt (Step 09.2). Production only. */

function showUpdateBanner(worker: ServiceWorker) {
    if (document.getElementById('pwa-update')) return;
    const banner = document.createElement('div');
    banner.id = 'pwa-update';
    banner.setAttribute('role', 'status');
    banner.className =
        'fixed inset-x-3 top-3 z-50 mx-auto flex max-w-[400px] items-center justify-between gap-3 rounded-2xl border border-brand bg-brand-soft px-4 py-3 text-ink shadow-lg';
    const text = document.createElement('span');
    text.textContent = 'A new version is ready.';
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = 'Reload';
    button.className = 'min-h-11 rounded-xl bg-brand px-4 font-semibold text-white';
    button.addEventListener('click', () => worker.postMessage({ type: 'SKIP_WAITING' }));
    banner.append(text, button);
    document.body.append(banner);
}

export function registerServiceWorker() {
    if (!import.meta.env.PROD || !('serviceWorker' in navigator)) return;

    // The first install also fires `controllerchange` (clients.claim): only an update should reload the page.
    const hadController = Boolean(navigator.serviceWorker.controller);
    let reloading = false;
    navigator.serviceWorker.addEventListener('controllerchange', () => {
        if (!hadController || reloading) return;
        reloading = true;
        window.location.reload();
    });

    window.addEventListener('load', () => {
        void navigator.serviceWorker.register('/sw.js').then((registration) => {
            const offer = () =>
                registration.waiting && navigator.serviceWorker.controller && showUpdateBanner(registration.waiting);
            offer();
            registration.addEventListener('updatefound', () => {
                registration.installing?.addEventListener('statechange', offer);
            });
        });
    });
}
