/* eigo service worker (Step 09.2).
 *
 * Privacy rule (D-1): this worker caches STATIC assets only. It never stores a page (Inertia/HTML) or
 * anything under /api, because those hold the student's study data. Navigations always go to the network;
 * when the network is down, the pre-cached static /offline.html is shown instead.
 */
const VERSION = 'v1';
const STATIC_CACHE = `eigo-static-${VERSION}`; // offline page + icons, replaced on every new version
const ASSET_CACHE = 'eigo-assets'; // /build/* files: content-hashed, so safe to keep across versions
const MAX_ASSETS = 80;
const PRECACHE = ['/offline.html', '/icons/icon-192.png', '/icons/icon-512.png', '/icons/apple-touch-icon.png'];

self.addEventListener('install', (event) => {
    // No skipWaiting here: a new version waits until the page offers a reload (so a round is never cut off).
    event.waitUntil(caches.open(STATIC_CACHE).then((cache) => cache.addAll(PRECACHE)));
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) =>
                Promise.all(
                    keys.filter((key) => key !== STATIC_CACHE && key !== ASSET_CACHE).map((key) => caches.delete(key)),
                ),
            )
            .then(() => self.clients.claim()),
    );
});

self.addEventListener('message', (event) => {
    if (event.data && event.data.type === 'SKIP_WAITING') self.skipWaiting();
});

async function trimAssets(cache) {
    const keys = await cache.keys();
    for (const request of keys.slice(0, Math.max(0, keys.length - MAX_ASSETS))) await cache.delete(request);
}

self.addEventListener('fetch', (event) => {
    const request = event.request;
    if (request.method !== 'GET') return;
    const url = new URL(request.url);
    if (url.origin !== self.location.origin) return;

    // Pages: network only. Offline -> the static explanation page. The response is never stored.
    if (request.mode === 'navigate') {
        event.respondWith(fetch(request).catch(() => caches.match('/offline.html')));
        return;
    }

    // Static, content-hashed build output (JS, CSS, fonts): cache first.
    if (url.pathname.startsWith('/build/')) {
        event.respondWith(
            caches.open(ASSET_CACHE).then(async (cache) => {
                const hit = await cache.match(request);
                if (hit) return hit;
                const response = await fetch(request);
                if (response.ok) {
                    await cache.put(request, response.clone());
                    await trimAssets(cache);
                }
                return response;
            }),
        );
        return;
    }

    // Icons: cache first. Everything else (/api/*, Inertia XHR, /up ...) is left to the network untouched.
    if (url.pathname.startsWith('/icons/')) {
        event.respondWith(caches.match(request).then((hit) => hit || fetch(request)));
    }
});
