import { writeFileSync } from 'node:fs';
import { check, code, COMPANY, expect, press, session, TEAM, test, type } from './support';

for (const [person, home] of [
    ['manager', '/packages'],
    ['field', '/portal'],
    ['agent', '/agent/bookings'],
]) {
    test(`${person} signs in`, async ({ page }) => {
        await page.goto(`${COMPANY}/login`);
        await check(page);
        await type(page.getByLabel('Email'), `${person}@example.com`);
        await type(page.getByLabel('Password'), 'password');
        await press(page.getByRole('button', { name: 'Sign in' }));

        await expect(page).toHaveURL(COMPANY + home);
        await page.context().storageState({ path: session(person) });
    });
}

for (const [person, site] of [
    ['admin', COMPANY],
    ['owner', TEAM],
]) {
    test(`${person} sets up two-step sign-in before anything else`, async ({ page }) => {
        await page.goto(`${site}/login`);
        await type(page.getByLabel('Email'), `${person}@example.com`);
        await type(page.getByLabel('Password'), 'password');
        await press(page.getByRole('button', { name: 'Sign in' }));

        await expect(page).toHaveURL(`${site}/account/two-step`);
        await check(page);
        const key = (await page.getByText(/^([A-Z2-7]{4} ){4,}/).textContent()) ?? '';
        await type(page.getByLabel('Code'), code(key));
        await press(page.getByRole('button', { name: 'Turn on two-step sign-in' }));

        await expect(page.getByRole('heading', { name: 'Save your recovery codes' })).toBeVisible();
        await check(page);
        writeFileSync(`test-results/${person}.key`, key);
        await page.context().storageState({ path: session(person) });
    });
}
