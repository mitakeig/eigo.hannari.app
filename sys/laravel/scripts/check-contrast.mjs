// Verifies WCAG 2.x contrast of the colour pairs the UI uses (Step 09.1).
// Text pairs need 4.5:1; non-text parts (icons, borders of controls, progress) need 3:1.
// Token values are read from resources/css/app.css so the check follows the real theme.
import { readFileSync } from 'node:fs';

const css = readFileSync(new URL('../resources/css/app.css', import.meta.url), 'utf8');
const token = (name) => {
    const m = css.match(new RegExp(String.raw`--color-${name}:\s*(#[0-9a-fA-F]{6})`));
    if (!m) throw new Error(`token --color-${name} not found in app.css`);
    return m[1];
};
const t = Object.fromEntries(
    ['canvas', 'ink', 'brand', 'brand-soft', 'pink', 'pink-ink', 'muted', 'line'].map((n) => [n, token(n)]),
);
const white = '#ffffff';

function luminance(hex) {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
    const lin = (c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
function ratio(a, b) {
    const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
    return (x + 0.05) / (y + 0.05);
}

// [label, foreground, background, minimum]
const TEXT = 4.5;
const UI = 3;
const pairs = [
    ['body text on canvas', t.ink, t.canvas, TEXT],
    ['body text on white card', t.ink, white, TEXT],
    ['body text on soft blue', t.ink, t['brand-soft'], TEXT],
    ['secondary text on canvas', t.muted, t.canvas, TEXT],
    ['secondary text on white', t.muted, white, TEXT],
    ['secondary text on soft blue', t.muted, t['brand-soft'], TEXT],
    ['blue link/active tab on white', t.brand, white, TEXT],
    ['blue link on canvas', t.brand, t.canvas, TEXT],
    ['white text on blue button', white, t.brand, TEXT],
    ['pink text on canvas', t['pink-ink'], t.canvas, TEXT],
    ['pink text on white', t['pink-ink'], white, TEXT],
    ['pink text on soft blue', t['pink-ink'], t['brand-soft'], TEXT],
    ['dark text on pink fill', t.ink, t.pink, TEXT],
    ['pink text on light pink tower floor', t['pink-ink'], '#ffd3e3', TEXT],
    ['dark text on light pink chip', t.ink, '#ffd3e3', TEXT],
    ['dark blue chip text on soft blue', '#1f3fd1', t['brand-soft'], TEXT],
    ['dark text on warning yellow', t.ink, '#fff6d6', TEXT],
    ['warning border on yellow', '#8a6a00', '#fff6d6', UI],
    ['control border on white', t.muted, white, UI],
    ['correct-answer border on soft blue', '#1f3fd1', t['brand-soft'], UI],
    ['blue focus ring on canvas', t.brand, t.canvas, UI],
    ['blue focus ring on white', t.brand, white, UI],
    ['white ring on blue card', white, t.brand, UI],
    // Step 15: with a photo behind the page, all text sits on solid white cards.
    ['body text on a white card over a background photo', t.ink, white, TEXT],
    ['secondary text on a white card over a background photo', t.muted, white, TEXT],
    ['link text on a white card over a background photo', t.brand, white, TEXT],
    ['pink error text on a white card (photos page)', t['pink-ink'], white, TEXT],
    ['lock icon on a white card', t.muted, white, UI],
];

let failed = 0;
for (const [label, fg, bg, min] of pairs) {
    const r = ratio(fg, bg);
    const ok = r >= min;
    if (!ok) failed++;
    console.log(`${ok ? 'OK  ' : 'FAIL'} ${r.toFixed(2).padStart(5)}:1 (need ${min})  ${label}  ${fg} on ${bg}`);
}
if (failed > 0) {
    console.error(`\n${failed} pair(s) below the required contrast.`);
    process.exit(1);
}
console.log(`\nAll ${pairs.length} pairs pass.`);
