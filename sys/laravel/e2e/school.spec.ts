import { expect, test } from '@playwright/test';

// Demo accounts exist only in local development (`laravel migrate:fresh --seed`).
test('add a school-test mistake: it is listed, kept in Review, and can be deleted', async ({ page }) => {
    await page.goto('/login');
    await page.getByLabel('Login name').fill('demo-student');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();

    await page.goto('/review');
    await page.getByRole('link', { name: 'Add a mistake from a school test' }).click();
    await expect(page.getByRole('heading', { name: 'Add a mistake from a school test' })).toBeVisible();

    const stem = `Playwright ${Date.now()}: my sister ____ to school by bus.`;
    await page.getByLabel('Sentence (use ____ for the blank)').fill(stem);
    await page.getByLabel('Choice 1', { exact: true }).fill('goes');
    await page.getByLabel('Choice 2', { exact: true }).fill('go');
    await page.getByLabel('Choice 3', { exact: true }).fill('going');
    await page.getByLabel('Choice 4', { exact: true }).fill('gone');
    await page.getByRole('button', { name: 'Add to my review' }).click();
    await expect(page.getByRole('status').filter({ hasText: 'Added' })).toBeVisible();
    await expect(page.getByRole('listitem').filter({ hasText: 'Playwright' }).first()).toBeVisible();

    // It is in the review queue, due tomorrow (not today).
    await page.goto('/review');
    const line = page.getByRole('listitem').filter({ hasText: 'Playwright' }).first();
    await expect(line).toContainText('Step 1 of 4');
    await expect(line).not.toContainText('Due today');

    // Clean up.
    await page.goto('/school');
    const mine = page.getByRole('listitem').filter({ hasText: 'Playwright' });
    const count = await mine.count();
    for (let n = 0; n < count; n++) await mine.first().getByRole('button', { name: 'Delete' }).click();
    await expect(page.getByRole('listitem').filter({ hasText: 'Playwright' })).toHaveCount(0);
});
