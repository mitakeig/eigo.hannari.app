// Runs Lighthouse (accessibility + best practices, phone profile) on the main screens (Step 09.3).
// Needs the production build served on http://localhost:8000 with the demo data, and Google Chrome.
//   node scripts/lighthouse-audit.mjs
// Lighthouse is fetched on demand by npx (not a project dependency). Reports go to the temp folder.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium } from '@playwright/test';

const out = mkdtempSync(join(tmpdir(), 'eigo-lh-'));
const base = 'http://localhost:8000';
let cookie = '';
const headersFile = join(out, 'headers.json');
const browser = await chromium.launch({ channel: 'chrome' });
const context = await browser.newContext();
const page = await context.newPage();

function audit(path, name) {
    const file = join(out, `${name}.json`);
    execFileSync(
        'npx',
        [
            '--yes',
            'lighthouse',
            base + path,
            ...(cookie ? [`--extra-headers=${headersFile}`] : []),
            '--only-categories=accessibility,best-practices',
            '--output=json',
            `--output-path=${file}`,
            '--quiet',
            '--chrome-flags=--headless=new',
        ],
        { stdio: 'inherit', shell: true },
    );
    const report = JSON.parse(readFileSync(file, 'utf8'));
    const scores = Object.fromEntries(Object.values(report.categories).map((c) => [c.id, Math.round(c.score * 100)]));
    const failing = Object.values(report.audits).filter(
        (a) =>
            a.score !== null && a.score < 1 && a.scoreDisplayMode !== 'informative' && a.scoreDisplayMode !== 'manual',
    );
    console.log(`\n${path}  ${JSON.stringify(scores)}`);
    for (const a of failing) console.log(`  - ${a.id}: ${a.title}`);
    return scores;
}

let worst = 100;
const take = (s) => (worst = Math.min(worst, ...Object.values(s)));
take(audit('/login', 'login'));
await page.goto(`${base}/login`);
await page.getByLabel('Login name').fill('demo-student');
await page.getByLabel('Password').fill('password');
await page.getByRole('button', { name: 'Sign in' }).click();
await page.waitForURL(`${base}/`);
// Lighthouse launches its own Chrome: hand it the session cookie (never printed or stored).
cookie = (await context.cookies()).map((c) => `${c.name}=${c.value}`).join('; ');
writeFileSync(headersFile, JSON.stringify({ Cookie: cookie }));
for (const [path, name] of [
    ['/', 'home'],
    ['/tower', 'tower'],
    ['/review', 'review'],
    ['/settings', 'settings'],
    ['/summary', 'summary'],
]) {
    take(audit(path, name));
}
await browser.close();
console.log(`\nLowest score: ${worst}. Reports: ${out}`);
