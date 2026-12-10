import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

// Demo accounts exist only in local development (`laravel migrate:fresh --seed`).
const LOGIN = 'demo-student';
const PASSWORD = 'password';

async function signIn(page: Page) {
    await page.goto('/login');
    await page.getByLabel('Login name').fill(LOGIN);
    await page.getByLabel('Password').fill(PASSWORD);
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();
}

async function roundsDone(page: Page): Promise<number> {
    const label = await page.getByRole('img', { name: /rounds done today/ }).getAttribute('aria-label');
    return Number(label?.match(/^(\d+) of/)?.[1]);
}

async function noHorizontalScroll(page: Page) {
    const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, 'horizontal overflow at 390 px').toBeLessThanOrEqual(0);
}

/** Every visible button and link is at least 44 x 44 px (small inline text links excluded by name). */
async function tapTargetsAreBigEnough(page: Page) {
    const small = await page.evaluate(() =>
        [...document.querySelectorAll<HTMLElement>('a[href], button')]
            .filter((el) => el.offsetParent !== null)
            .map((el) => ({
                text: (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 30),
                box: el.getBoundingClientRect(),
            }))
            .filter(({ box }) => box.height < 43.5 || box.width < 43.5)
            .map(({ text, box }) => `${text} (${Math.round(box.width)}x${Math.round(box.height)})`),
    );
    expect(small, 'tap targets smaller than 44 px').toEqual([]);
}

test('sign in, finish a round, see Home and Tower update', async ({ page }) => {
    await signIn(page);
    const before = await roundsDone(page);
    await noHorizontalScroll(page);
    await tapTargetsAreBigEnough(page);

    await page.getByRole('link', { name: /Start next round|Continue round/ }).click();
    for (let n = 1; n <= 5; n++) {
        await expect(page.getByRole('list', { name: 'Choices' })).toBeVisible();
        if (n === 1) {
            await noHorizontalScroll(page);
            await tapTargetsAreBigEnough(page);
        }
        await page.getByRole('list', { name: 'Choices' }).getByRole('button').first().click();
        // The feedback says "Correct" or "Incorrect" in words, not only in colour.
        await expect(page.getByRole('heading', { name: /^(✓ Correct|Incorrect)/ })).toBeVisible();
        await page.getByRole('button', { name: n === 5 ? 'Finish round' : 'Next' }).click();
    }
    await expect(page.getByRole('heading', { name: 'Round complete' })).toBeVisible();
    await expect(page.getByText(/of 5 correct/)).toBeVisible();

    await page.getByRole('link', { name: 'Back to Home' }).click();
    await expect.poll(() => roundsDone(page)).toBe(before + 1);

    await page.getByRole('link', { name: 'Tower' }).click();
    await expect(page.getByRole('heading', { name: 'Your tower' })).toBeVisible();
    await noHorizontalScroll(page);
    await tapTargetsAreBigEnough(page);

    await page.getByRole('link', { name: 'Review' }).click();
    await expect(page.getByRole('heading', { name: 'Review queue' })).toBeVisible();
    await noHorizontalScroll(page);
});

test('a reload in the middle of a round returns to the same question', async ({ page }) => {
    await signIn(page);
    await page.getByRole('link', { name: /Start next round|Continue round/ }).click();
    const stem = await page.getByRole('heading', { level: 1 }).textContent();
    await page.reload();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(stem ?? '');
});
