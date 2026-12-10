import { expect, test } from '@playwright/test';

// Needs the production build (`npm run build`) served by the app: the service worker is registered only there.
// With the Vite dev server (public/hot present) no worker is registered and these tests skip.

async function workerReady(page: import('@playwright/test').Page) {
    return page.evaluate(async () => {
        if (!('serviceWorker' in navigator)) return false;
        const registration = await Promise.race([
            navigator.serviceWorker.ready,
            new Promise<null>((resolve) => setTimeout(() => resolve(null), 8000)),
        ]);
        return registration !== null;
    });
}

test('manifest makes the app installable and standalone', async ({ page, request }) => {
    await page.goto('/login');
    const href = await page.locator('link[rel="manifest"]').getAttribute('href');
    const manifest = await (await request.get(href!)).json();
    expect(manifest.display).toBe('standalone');
    expect(manifest.theme_color).toBe('#2B4EFF');
    expect(manifest.start_url).toBe('/');
    const sizes = manifest.icons.map((i: { sizes: string; purpose: string }) => `${i.sizes}/${i.purpose}`);
    expect(sizes).toEqual(expect.arrayContaining(['192x192/any', '512x512/any', '512x512/maskable']));
    for (const icon of manifest.icons) expect((await request.get(icon.src)).status()).toBe(200);
});

test('offline: pages show the notice, and no page or API response is ever cached', async ({ page, context }) => {
    await page.goto('/login');
    test.skip(!(await workerReady(page)), 'no service worker (dev server): run against `npm run build` output');

    // Sign in so there is personal data around, then visit a page and the API while online.
    await page.getByLabel('Login name').fill('demo-student');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();
    await page.evaluate(() => fetch('/api/today').then((r) => r.json()));
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();

    // The caches hold static files only.
    const cached = await page.evaluate(async () => {
        const urls: string[] = [];
        for (const name of await caches.keys()) {
            for (const request of await (await caches.open(name)).keys()) urls.push(new URL(request.url).pathname);
        }
        return urls;
    });
    expect(cached.length).toBeGreaterThan(0);
    for (const path of cached) {
        expect(path, `cached ${path}`).toMatch(/^\/(build\/|icons\/|offline\.html$)/);
    }

    // Offline: a navigation gets the explanation page, not a stale copy of a real page.
    await context.setOffline(true);
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Connection needed' })).toBeVisible();
    await expect(page.getByText('Today’s build')).toHaveCount(0);
    // The API is not answered from a cache either.
    const apiOffline = await page.evaluate(() =>
        fetch('/api/today').then(
            () => 'answered',
            () => 'failed',
        ),
    );
    expect(apiOffline).toBe('failed');
    await context.setOffline(false);
});
