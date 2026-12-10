import { defineConfig } from '@playwright/test';

/** The app must be running (`make up`, or `make dev`) with the demo data (`laravel migrate:fresh --seed`).
 *  Uses the installed Google Chrome, so no browser download is needed. Phone-sized viewport (390 px). */
export default defineConfig({
    testDir: './e2e',
    timeout: 60_000,
    workers: 1,
    reporter: 'list',
    use: {
        baseURL: 'http://localhost:8000',
        channel: 'chrome',
        viewport: { width: 390, height: 844 },
        hasTouch: true,
    },
});
