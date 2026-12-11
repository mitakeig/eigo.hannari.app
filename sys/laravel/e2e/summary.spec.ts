import { expect, test } from '@playwright/test';

// Demo accounts exist only in local development (`laravel migrate:fresh --seed`).
test('finishing a round shows up in the weekly summary', async ({ page }) => {
    await page.goto('/login');
    await page.getByLabel('Login name').fill('demo-student');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();

    const questions = async () => {
        await page.goto('/summary');
        await expect(page.getByRole('heading', { name: 'This week', level: 1 })).toBeVisible();
        const text = await page.locator('[data-card="Questions"]').innerText();
        return Number(text);
    };
    const before = await questions();

    await page.goto('/round');
    for (let n = 1; n <= 5; n++) {
        await page.getByRole('list', { name: 'Choices' }).getByRole('button').first().click();
        await page.getByRole('button', { name: n === 5 ? 'Finish round' : 'Next' }).click();
    }
    await expect(page.getByRole('heading', { name: 'Round complete' })).toBeVisible();

    expect(await questions()).toBe(before + 5);
    await expect(page.getByText('Days studied', { exact: true })).toBeVisible();
    // No horizontal scroll at 390 px.
    const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
});
