// Renders public/icons/icon.svg to the PNG sizes the manifest and iOS need (Step 09.2).
// Run once after changing the SVG: `node scripts/make-icons.mjs` (uses Playwright's Chrome).
import { readFileSync, writeFileSync } from 'node:fs';
import { chromium } from '@playwright/test';

const svg = readFileSync(new URL('../public/icons/icon.svg', import.meta.url), 'utf8');
// Maskable icons keep important content inside the central 80 %: scale the artwork down, keep the blue bleed.
const maskable = svg
    .replace(
        '<rect width="512" height="512" fill="#2B4EFF"/>',
        '<rect width="512" height="512" fill="#2B4EFF"/><g transform="translate(51.2 51.2) scale(0.8)">',
    )
    .replace('</svg>', '</g></svg>')
    .replace(/<rect width="512" height="512" fill="#2B4EFF"\/><g/, '<rect width="512" height="512" fill="#2B4EFF"/><g');
// the background rect inside the group would be drawn twice; drop it from the scaled group
const maskableSvg = maskable.replace(/(<g transform[^>]*>)\s*<rect width="512" height="512" fill="#2B4EFF"\/>/, '$1');

const targets = [
    ['icon-192.png', svg, 192],
    ['icon-512.png', svg, 512],
    ['icon-maskable-512.png', maskableSvg, 512],
    ['apple-touch-icon.png', svg, 180],
];

const browser = await chromium.launch({ channel: 'chrome' });
const page = await browser.newPage();
for (const [name, source, size] of targets) {
    await page.setViewportSize({ width: size, height: size });
    await page.setContent(
        `<style>html,body{margin:0;background:#2B4EFF}svg{display:block;width:${size}px;height:${size}px}</style>${source}`,
    );
    const png = await page.screenshot({ type: 'png', clip: { x: 0, y: 0, width: size, height: size } });
    writeFileSync(new URL(`../public/icons/${name}`, import.meta.url), png);
    console.log('wrote', name);
}
await browser.close();
