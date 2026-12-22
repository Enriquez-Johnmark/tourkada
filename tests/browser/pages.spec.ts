import { check, COMPANY, emailedLink, expect, session, TEAM, test } from './support';

/** Every page each person can open. A pattern means: follow the first link that matches it. */
const PAGES: [person: string, site: string, pages: (string | [from: string, ...links: string[]])[]][] = [
    [
        'manager',
        COMPANY,
        [
            '/packages',
            '/packages/create',
            ['/packages', 'a[href*="/edit"]'],
            '/departures',
            '/departures/calendar',
            '/departures/create',
            ['/departures', 'a[href*="/edit"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/guests"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/check-in"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/emails"]'],
            '/emails',
            '/schedules',
            '/schedules/create',
            ['/schedules', 'a[href$="/edit"]'],
            '/blackout-dates',
            '/bookings',
            '/bookings?show=requests',
            '/bookings/create',
            ['/bookings/create', 'a[href$="/bookings/create"]:not([href="/bookings/create"])'],
            ['/bookings', 'main table a'],
            ['/bookings', 'main table a', 'a[href$="/guests/create"]'],
            ['/bookings', 'main table a', 'a[href*="/guests/"][href$="/edit"]'],
            '/affiliate-codes',
            '/affiliate-codes/create',
            ['/affiliate-codes', 'a[href$="/edit"]'],
            '/reports',
            '/account',
            '/account/two-step',
        ],
    ],
    [
        'admin',
        COMPANY,
        [
            '/setup',
            '/staff',
            '/staff/create',
            ['/staff', 'main a[href*="/edit"]'],
            '/settings',
            '/settings/support',
            '/settings/export',
            '/audit-log',
            '/account/two-step',
        ],
    ],
    ['field', COMPANY, ['/', ['/', 'a[href$="/check-in"]']]],
    [
        'agent',
        COMPANY,
        [
            '/agent/bookings',
            ['/agent/bookings', 'main table a'],
            ['/agent/bookings', 'main table a', 'a[href$="/guests/create"]'],
            ['/agent/bookings', 'main table a', 'a[href*="/guests/"][href$="/edit"]'],
            '/agent/bookings/create',
            ['/agent/bookings/create', 'a[href*="/agent/departures/"]'],
            '/agent/referrals',
        ],
    ],
    ['owner', TEAM, ['/companies', '/companies/create', ['/companies', 'main table a'], '/staff', '/audit-log']],
];

for (const [person, site, pages] of PAGES) {
    test.describe(`as ${person}`, () => {
        test.use({ storageState: session(person) });

        for (const target of pages) {
            const [path, ...links] = typeof target === 'string' ? [target] : target;

            test([path, ...links].join(' then '), async ({ page }) => {
                await page.goto(site + path);
                await expect(page.getByRole('heading', { level: 1 })).toBeVisible();

                for (const link of links) {
                    const href = await page.locator(link).first().getAttribute('href');
                    await page.goto(new URL(href as string, site).href);
                    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
                }

                await check(page);
            });
        }
    });
}

test('signed-out pages', async ({ page }) => {
    for (const path of ['/login', '/forgot-password']) {
        await page.goto(COMPANY + path);
        await check(page);
    }

    await page.goto(COMPANY.replace('red-carabao.', ''));
    await check(page);
    await page.goto(`${COMPANY}/no-such-page`);
    await check(page, { isError: true });
});

test('a forgotten password', async ({ page }) => {
    await page.goto(`${COMPANY}/forgot-password`);
    await page.getByLabel('Email').fill('field@example.com');
    await page.getByRole('button').last().click();
    await expect(page.getByRole('status')).toBeVisible();

    await page.goto(emailedLink('/reset-password/'));
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await check(page);
});
