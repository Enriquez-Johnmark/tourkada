import { COMPANY, expect, test } from './support';

/** Kilobytes of scripts, styles and fonts on a first visit. More than this and a slow phone waits too long. */
const LIMIT = 300;

test('the booking site is light and asks nobody else for anything', async ({ page }) => {
    const sizes: Promise<number>[] = [];
    const others: string[] = [];
    page.on('requestfinished', (request) => {
        if (!request.url().startsWith(COMPANY) && !request.url().startsWith('data:')) {
            others.push(request.url());
        }

        if (['script', 'stylesheet', 'font'].includes(request.resourceType())) {
            sizes.push(request.sizes().then((size) => size.responseBodySize));
        }
    });

    await page.goto(COMPANY);
    await page.waitForLoadState('networkidle');

    const total = (await Promise.all(sizes)).reduce((sum, size) => sum + size, 0) / 1024;
    expect(total).toBeGreaterThan(100);
    expect(total).toBeLessThan(LIMIT);
    expect(others).toEqual([]);
});
