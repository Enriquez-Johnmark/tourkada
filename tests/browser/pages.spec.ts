import type { Page } from '@playwright/test';
import { themes } from '../../resources/js/lib/themes';
import { check, COMPANY, emailedLink, expect, session, TEAM, test } from './support';

/** Every page each person can open. A pattern means: follow the first link that matches it. */
const PAGES: [person: string, site: string, pages: (string | [from: string, ...links: string[]])[]][] = [
    [
        'manager',
        COMPANY,
        [
            '/portal',
            '/messages',
            ['/messages', 'main table a'],
            '/guest-reviews',
            '/posts',
            '/posts/create',
            ['/posts', 'main table a'],
            '/packages',
            '/packages/create',
            ['/packages', 'a[href*="/edit"]'],
            '/departures',
            '/departures/calendar',
            '/departures/create',
            ['/departures', 'a[href*="/edit"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/guests"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/check-in"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/guests"]', 'a[href$="/passengers"]'],
            ['/departures', 'a[href*="/edit"]', 'a[href$="/emails"]'],
            '/emails',
            '/schedules',
            '/schedules/create',
            ['/schedules', 'a[href$="/edit"]'],
            '/blackout-dates',
            '/cancelled-days/create',
            '/vouchers/create',
            '/customers',
            ['/customers', 'a[href^="/customers/"]'],
            '/vehicles',
            ['/vehicles', 'a[href$="/edit"]'],
            ['/vehicles', 'a[href$="/offer"]'],
            ['/vehicles', 'a[href$="/days"]'],
            '/rides',
            '/rides/create',
            ['/rides', 'main li a'],
            '/ride-bookings/create',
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
            '/reports/money',
            '/payments/online',
            '/invoices',
            '/invoices?show=written',
            '/account',
            '/account/two-step',
            '/help',
            ['/help', 'main li a'],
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
            '/settings/company',
            '/settings/terms',
            '/settings/site/features',
            '/settings/site',
            '/settings/site/first-page',
            '/settings/site/look',
            '/settings/site/places',
            ['/settings/site/places', 'main li a'],
            '/settings/tax',
            '/settings/support',
            '/settings/import',
            '/settings/button',
            '/settings/export',
            '/settings/guest-details?search=hannah@example.com',
            '/audit-log',
            '/account/two-step',
        ],
    ],
    ['field', COMPANY, ['/portal', ['/portal', 'a[href$="/check-in"]']]],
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
    [
        'owner',
        TEAM,
        [
            '/companies',
            '/companies/create',
            ['/companies', 'main table a'],
            '/demonstrations',
            '/notices',
            '/help',
            '/staff',
            '/audit-log',
        ],
    ],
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

                // Each page says where its own help is...
                if (!page.url().includes('/help')) {
                    await expect(page.getByRole('link', { name: 'Help', exact: true })).toHaveAttribute(
                        'href',
                        /^\/help\/./,
                    );
                }

                await check(page);
            });
        }
    });
}

/** Show the booking site's pages with something else in what the server sent. */
async function rewrite(page: Page, sent: RegExp, instead: string) {
    await page.route(`${COMPANY}/**`, async (route) => {
        if (route.request().resourceType() !== 'document') {
            return route.continue();
        }

        // Only the browser itself finds a name that ends in .localhost...
        const url = new URL(route.request().url());
        const headers = { ...route.request().headers(), host: url.host };
        url.hostname = '127.0.0.1';
        const response = await route.fetch({ url: url.href, headers });
        const body = (await response.text()).replace(sent, instead);
        await route.fulfill({ response, body });
    });
}

// The company picks the color, and every shade on its site comes from it...
for (const color of ['#9b2c1f', '#0f5c63', '#1d3fa8', '#5b5b5b', '#7a5c00', '#c2185b']) {
    test(`the booking site in ${color}`, async ({ page }) => {
        await rewrite(page, /"brand_color":"#[0-9a-f]{6}"/, `"brand_color":"${color}"`);

        for (const path of ['/', '/tours/panglao-island-hopping']) {
            await page.goto(COMPANY + path);
            await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
            const shown = await page.evaluate(() =>
                getComputedStyle(document.documentElement).getPropertyValue('--primary').trim(),
            );
            expect(shown).toBe(color);
            await check(page);
        }

        await page.goto(COMPANY + (await page.locator('a[href^="/book/"]').first().getAttribute('href')));
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        await check(page);
    });
}

// A theme changes letters, corners and shades, so each one is read on the pages that sell a trip...
for (const { id, name, colors } of themes) {
    test(`the booking site in ${name}`, async ({ page }) => {
        const color = colors[0]![1];
        await rewrite(
            page,
            /"brand_color":"#[0-9a-f]{6}","theme":"[a-z]+"/,
            `"brand_color":"${color}","theme":"${id}"`,
        );

        for (const path of [
            '/',
            '/tours/panglao-island-hopping',
            '/places/bohol',
            '/reviews',
            '/contact',
            '/gift-vouchers',
        ]) {
            await page.goto(COMPANY + path);
            await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
            await expect(page.locator('.site')).toHaveAttribute('data-theme', id);
            await check(page);
        }

        await page.goto(COMPANY);
        for (const [, suggested] of colors) {
            await page.evaluate((color) => {
                document.documentElement.style.setProperty('--primary', color);
            }, suggested);
            await check(page);
        }

        await page.goto(COMPANY + (await page.locator('a[href^="/book/"]').first().getAttribute('href')));
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        await check(page);
    });
}

test('a trip says how active it is and what is best about it', async ({ page }) => {
    await page.goto(COMPANY);
    const card = page.getByRole('listitem').filter({ has: page.getByRole('link', { name: 'Siquijor Long Weekend' }) });
    await expect(card.getByText('Activity: moderate, 3 of 5')).toBeVisible();

    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    await expect(page.getByRole('list', { name: 'In short' })).toContainText('Activity: moderate');
    await expect(page.getByRole('heading', { name: 'How active it is: moderate, 3 of 5' })).toBeVisible();
    await expect(page.getByText('A few hours of walking or swimming a day')).toBeVisible();
    const highlights = page.getByRole('region', { name: 'Highlights' });
    await expect(highlights.getByRole('listitem')).toHaveCount(3);
    await check(page);

    // A trip without them says nothing about it...
    await rewrite(page, /"activity_level":"moderate","highlights":\[[^\]]*\]/, '"activity_level":null,"highlights":[]');
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Day by day' })).toBeVisible();
    await expect(page.getByRole('list', { name: 'In short' })).not.toContainText('Activity');
    await expect(page.getByRole('heading', { name: /How active it is/ })).toHaveCount(0);
    await expect(highlights).toHaveCount(0);
});

test('a trip says who it suits', async ({ page }) => {
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    const suitability = page.getByRole('region', { name: 'Is this trip right for you?' });
    await expect(suitability.getByRole('heading', { name: 'Good for' })).toBeVisible();
    await expect(suitability.getByRole('heading', { name: 'Not for' })).toBeVisible();
    await expect(suitability.getByRole('listitem')).toHaveCount(5);
    await expect(suitability.getByRole('heading', { name: /How active it is/ })).toBeVisible();
    await expect(suitability.getByRole('link', { name: 'Ask us before you book' })).toBeVisible();

    // A trip that only says how active it is asks no question...
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    await expect(page.getByRole('heading', { name: 'How active it is: light, 2 of 5' })).toBeVisible();
    await expect(suitability).toHaveCount(0);
});

test('links lead to the parts of a trip and say where you are', async ({ page }) => {
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    const links = page.getByRole('navigation', { name: 'On this page' });
    await expect(links.locator('[aria-current]')).toHaveCount(0);

    for (const link of await links.getByRole('link').all()) {
        const heading = page.locator((await link.getAttribute('href'))!);
        await link.click();
        await expect(link).toHaveAttribute('aria-current', 'location');
        await expect(link).toBeInViewport({ ratio: 1 });
        // Below the links, and not far below...
        const bar = (await links.boundingBox())!;
        const top = (await heading.boundingBox())!.y;
        expect(top).toBeGreaterThanOrEqual(bar.y + bar.height);
        expect(top).toBeLessThan(bar.y + bar.height + 60);
    }

    await expect(links.locator('[aria-current]')).toHaveCount(1);
    await check(page);

    // On a screen that is not high, such as a phone on its side, they go away with the page.
    await page.setViewportSize({ width: 800, height: 380 });
    await page.getByRole('heading', { name: 'Before you book' }).scrollIntoViewIfNeeded();
    await expect(links).not.toBeInViewport();
});

const itinerary = /"itinerary":\[.*?"stay":(?:null|"[^"]*")\}\],"inclusions"/;
const plainDay = { title: 'Out and back', description: null, stops: [], meals: [], stay: null };

test('a trip shows its route on a map', async ({ page }) => {
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    const facts = page.getByRole('list', { name: 'In short' });
    await expect(facts).toContainText('3 days and 2 nights in Siquijor');
    await expect(facts).toContainText('6 places');
    await expect(facts).toContainText('4 meals included');

    const map = page.getByRole('img', { name: /^Map of the route: Tagbilaran Pier, then Larena, then/ });
    await map.scrollIntoViewIfNeeded();
    await expect(map.getByText('Tulapos')).toBeVisible();
    // The pier is where the trip starts and where it ends.
    await expect(map.getByText('1 · 7')).toBeVisible();
    // The coast comes from our own server, once the map is near...
    await expect.poll(() => map.locator('path').first().getAttribute('d')).toMatch(/^M.{1000}/);
    await expect(page.getByText('Breakfast and lunch included')).toBeVisible();
    await expect(page.getByText('Sleep: Beach inn in San Juan').first()).toBeVisible();
    await check(page);
});

test('a trip without stops, meals and beds has no gaps', async ({ page }) => {
    await rewrite(page, itinerary, `"itinerary":${JSON.stringify([plainDay, plainDay])},"inclusions"`);
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    await expect(page.getByRole('heading', { name: 'Out and back' })).toHaveCount(2);
    await expect(page.getByRole('list', { name: 'In short' })).not.toContainText(/night|place|meal/);
    await expect(page.getByRole('img', { name: /^Map/ })).toHaveCount(0);
    await check(page);
});

test('a long trip shows its days one by one', async ({ page }) => {
    // The sample trips are short...
    const days = [1, 2, 3, 4, 5].map((day) => ({
        ...plainDay,
        title: `Stop ${day}`,
        description: `What we do at stop ${day}.`,
    }));
    await rewrite(page, itinerary, `"itinerary":${JSON.stringify(days)},"inclusions"`);
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    await expect(page.getByText('What we do at stop 1.')).toBeVisible();
    await expect(page.getByText('What we do at stop 5.')).toBeHidden();
    await check(page);

    await page.getByText('Stop 5', { exact: true }).click();
    await expect(page.getByText('What we do at stop 5.')).toBeVisible();
    await page.getByRole('button', { name: 'Open all days' }).click();
    await expect(page.getByText('What we do at stop 3.')).toBeVisible();
    await check(page);
    await page.getByRole('button', { name: 'Close all days' }).click();
    await expect(page.getByText('What we do at stop 1.')).toBeHidden();
});

test('a kind of trip on the first page narrows the list', async ({ page }) => {
    await page.goto(`${COMPANY}/?guests=2`);
    const kinds = page.getByRole('region', { name: 'Choose what you like' });
    await kinds.getByRole('link', { name: 'For families' }).click();
    await expect(page).toHaveURL(/guests=2.*kind=For(\+|%20)families.*#tours$/);
    const trips = page.getByRole('region', { name: /trips? you can book/ });
    await expect(trips.getByRole('heading', { level: 2 })).toBeInViewport();
    await expect(trips.getByRole('link', { name: 'Bohol Countryside Day Tour' })).toBeVisible();
    await expect(trips.getByRole('link', { name: 'Siquijor Long Weekend' })).toHaveCount(0);
    await check(page);
});

test('a trip on paper has all its days, dates and the way to book', async ({ page }) => {
    const days = [1, 2, 3, 4, 5].map((day) => ({
        ...plainDay,
        title: `Stop ${day}`,
        description: `What we do at stop ${day}.`,
    }));
    await rewrite(page, itinerary, `"itinerary":${JSON.stringify(days)},"inclusions"`);
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    await expect(page.getByText('What we do at stop 5.')).toBeHidden();
    await expect(page.getByRole('heading', { name: 'Dates and prices for each guest' })).toBeHidden();

    // The browser says that it prints when its window opens. By then the map has its land...
    await page.evaluate(() => {
        window.print = () => window.dispatchEvent(new Event('beforeprint'));
    });
    await page.getByRole('button', { name: 'Print this trip' }).click();
    await page.emulateMedia({ media: 'print' });
    await expect(page.getByText('What we do at stop 5.')).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Dates and prices for each guest' })).toBeVisible();
    await expect(page.getByRole('row').first()).toContainText('₱1,800');
    await expect(page.getByText(`${COMPANY}/tours/panglao-island-hopping`)).toBeVisible();

    // What only works on a screen stays off the paper.
    for (const name of ['Main', 'On this page']) {
        await expect(page.getByRole('navigation', { name, exact: true })).toHaveCount(0);
    }
    await expect(page.getByRole('complementary', { name: 'Book this trip' })).toHaveCount(0);
    await expect(page.getByRole('link', { name: 'Choose a date' })).toHaveCount(0);

    // A map is drawn for the size of the paper, with its land.
    await page.unrouteAll();
    await page.emulateMedia({ media: 'screen' });
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    await page.evaluate(() => {
        window.print = () => window.dispatchEvent(new Event('beforeprint'));
    });
    await page.getByRole('button', { name: 'Print this trip' }).click();
    await page.emulateMedia({ media: 'print' });
    const map = page.getByRole('img', { name: /^Map of the route/ });
    await expect(map).toBeVisible();
    await expect(map.locator('path[d^="M"]').first()).toBeAttached();
    await expect(map.locator('> svg').first()).toHaveAttribute('viewBox', '0 0 624 416');
});

test('a place and its trips', async ({ page }) => {
    await page.goto(COMPANY);
    const places = page.getByRole('region', { name: 'Where we go' });
    await places.getByRole('link', { name: 'Bohol' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Bohol' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Bohol Countryside Day Tour' }).first()).toBeVisible();
    await expect(page.getByRole('link', { name: 'What to bring when you go island hopping' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Share this place' })).toBeVisible();
    await check(page);

    await page.getByRole('link', { name: 'Choose by date and guests' }).click();
    await expect(page).toHaveURL(/place=Bohol/);
    await expect(page.getByRole('link', { name: 'Panglao Island Hopping' })).toHaveCount(0);

    // A trip leads to its place, and a place to the others...
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    await page.getByRole('list', { name: 'In short' }).getByRole('link', { name: 'Siquijor' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Siquijor' })).toBeVisible();
    await check(page);
    await page.getByRole('link', { name: 'Panglao', exact: true }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Panglao' })).toBeVisible();
});

test('a trip without open dates says so on its place', async ({ page }) => {
    await rewrite(page, /"dates":\[\{.*?\}\]/, '"dates":[]');
    await page.goto(`${COMPANY}/places/panglao`);
    await expect(page.getByText('No open dates right now.')).toBeVisible();
    await expect(page.getByRole('list', { name: 'In short' })).not.toContainText(/Next trip|per guest/);
    await check(page);
});

test('the blog', async ({ page }) => {
    await page.goto(COMPANY);
    await page.getByRole('link', { name: 'Read the blog' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Travel stories and tips' })).toBeVisible();
    await check(page);

    await page.getByRole('link', { name: 'What to bring when you go island hopping' }).click();
    await expect(page.getByRole('heading', { level: 2, name: 'In your bag' })).toBeVisible();
    await check(page);

    await page.getByRole('link', { name: 'Travel tips' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Travel tips' })).toBeVisible();
    await check(page);
});

test('news by email', async ({ page }, { project }) => {
    await page.goto(`${COMPANY}/news`);
    await check(page);
    await page.getByLabel('Email address').fill(`reader.${project.name}@example.com`);
    await page.getByRole('button', { name: 'Send me news' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Look in your inbox' })).toBeVisible();
    await check(page);

    await expect.poll(() => emailedLink('/my-news/')).toContain('/my-news/');
    await page.goto(emailedLink('/my-news/'));
    await expect(page.getByRole('heading', { level: 1, name: /^Do you want news from/ })).toBeVisible();
    await check(page);
    await page.getByRole('button', { name: 'Yes, send me news' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'You get our news' })).toBeVisible();
    await check(page);
    await page.getByRole('button', { name: 'Stop these emails' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'You get no news from us' })).toBeVisible();
    await check(page);
});

test('what the company and its guests say', async ({ page }) => {
    await page.goto(COMPANY);
    await page.getByRole('link', { name: /^Read all \d+ reviews$/ }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'What our guests say' })).toBeVisible();
    await check(page);

    await page.goto(`${COMPANY}/reviews?trip=bohol-countryside-day-tour`);
    await expect(page.getByRole('heading', { level: 1, name: /^Reviews of/ })).toBeVisible();
    await check(page);

    await page.goto(`${COMPANY}/about`);
    await expect(page.getByRole('heading', { level: 2, name: 'How we travel' })).toBeVisible();
    await check(page);

    await page.getByRole('main').getByRole('link', { name: 'Common questions' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Common questions' })).toBeVisible();
    await page.getByText('Can we bring small children?').click();
    await expect(page.getByText('car seats')).toBeVisible();
    await check(page);
});

test('what the company does for the places it goes to', async ({ page }, { project }) => {
    const isPhone = project.name === 'phone';
    await page.goto(COMPANY);

    if (isPhone) {
        await page.getByRole('button', { name: 'Menu' }).click();
    }
    await page
        .getByRole('navigation', { name: isPhone ? 'Menu' : 'Main' })
        .getByRole('link', { name: 'Our impact' })
        .click();
    await expect(page.getByRole('heading', { level: 1, name: 'Our impact' })).toBeVisible();
    await expect(page.getByRole('heading', { level: 2, name: 'On the water' })).toBeVisible();
    await check(page);
});

test('a date says when booking opens', async ({ page }) => {
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    const later = page.getByRole('button', { name: /Later$/ });
    const next = page.getByRole('button', { name: /^Later dates/ });

    while (!(await later.isVisible())) {
        await next.click();
    }

    await later.click();
    const card = page.getByRole('complementary', { name: 'Book this trip' });
    await expect(card).toContainText(/Booking opens on \w+, \w+ \d+, \d{4}\./);
    await expect(card.getByRole('link', { name: /^Book/ })).toHaveCount(0);
    await check(page);
});

test('signed-out pages', async ({ page }) => {
    for (const path of ['/login', '/forgot-password']) {
        await page.goto(COMPANY + path);
        await check(page);
    }

    await page.goto(`${COMPANY.replace('red-carabao.', '')}/sign-in`);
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
