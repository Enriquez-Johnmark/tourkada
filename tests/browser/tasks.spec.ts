import type { Page } from '@playwright/test';
import { type AddressInfo, createServer } from 'node:net';
import { createInterface } from 'node:readline';
import { readFileSync } from 'node:fs';
import { themes } from '../../resources/js/lib/themes';
import {
    COMPANY,
    TEAM,
    check,
    choose,
    code,
    confirm,
    dayFromNow,
    emailedCode,
    emailedLink,
    expect,
    press,
    session,
    site,
    tabTo,
    test,
    type,
} from './support';

// Nothing here uses the mouse, so these also prove that each task can be done with the keyboard only.

/** One blue dot. */
const PICTURE = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPj/HwADBwIAMCbHYQAAAABJRU5ErkJggg==',
    'base64',
);

const suffix = () => test.info().project.name;

test.describe('the Tourkada team', () => {
    test.use({ storageState: session('owner') });

    test('adds a company', async ({ page }) => {
        await page.goto(`${TEAM}/companies`);
        await press(page.getByRole('link', { name: 'Add a company' }));
        await type(page.getByLabel('Company name'), `Amihan ${suffix()}`);
        await expect(page.getByLabel('Web address')).toHaveValue(`amihan-${suffix()}`);
        await type(page.getByLabel('Name', { exact: true }), 'Amy');
        await type(page.getByLabel('Email'), 'amy@example.com');
        await press(page.getByRole('button', { name: 'Add company and send invitation' }));

        await expect(page.getByRole('heading', { name: `Amihan ${suffix()}` })).toBeVisible();
        await expect(page.getByRole('link', { name: site(`amihan-${suffix()}`) })).toBeVisible();
        await check(page);

        await page.context().clearCookies();
        await page.goto(emailedLink('/invitations/'));
        await check(page);
        await type(page.getByLabel('New password', { exact: true }), 'a-long-sunny-password');
        await type(page.getByLabel('Repeat new password'), 'a-long-sunny-password');
        await press(page.getByRole('button', { name: 'Save and sign in' }));
        await expect(page.getByRole('heading', { name: 'Two-step sign-in' })).toBeVisible();
    });

    test('pauses a company', async ({ page }) => {
        await page.goto(`${TEAM}/companies`);
        await press(page.getByRole('link', { name: `Amihan ${suffix()}` }));
        await confirm(page.getByRole('button', { name: 'Suspend' }), 'Suspend');
        await expect(page.getByRole('button', { name: 'Reinstate' })).toBeVisible();

        await page.goto(`${site(`amihan-${suffix()}`)}/login`);
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        await check(page);
    });
});

test('a customer books for two', async ({ page }) => {
    await page.goto(COMPANY);
    await press(page.getByRole('link', { name: 'Panglao Island Hopping', exact: true }));
    await expect(page.getByRole('heading', { level: 1, name: 'Panglao Island Hopping' })).toBeVisible();
    await press(page.getByRole('link', { name: /^Book .* for 1 guest$/ }));

    await expect(page.getByRole('heading', { name: 'Book Panglao Island Hopping' })).toBeVisible();
    await type(page.getByLabel('Last name'), 'Santos');
    await tabTo(page.getByLabel('Birthday'));
    await page.keyboard.type('05041990');
    await tabTo(page.getByLabel('Nationality'));
    await page.keyboard.type('Philippines');
    await type(page.getByLabel('Email', { exact: true }), `maya-${suffix()}@example.com`);
    await type(page.getByLabel('Contact number', { exact: true }).first(), '0917');
    await type(page.getByLabel('Address'), '12 Mabini Street, Cebu City');

    await press(page.getByRole('button', { name: 'Add another guest' }));
    const child = page.getByRole('group', { name: 'Guest 2' });
    await tabTo(child.getByLabel('Price'));
    await page.keyboard.type('Child');
    await type(child.getByLabel('Last name'), 'Santos');
    await tabTo(child.getByLabel('Birthday'));
    await page.keyboard.type('05042018');
    await tabTo(child.getByLabel('Nationality'));
    await page.keyboard.type('Philippines');

    await tabTo(child.getByRole('checkbox', { name: /Kayak/ }));
    await page.keyboard.press('Space');
    await tabTo(page.getByRole('checkbox', { name: /Underwater photos/ }));
    await page.keyboard.press('Space');

    const contact = page.getByRole('group', { name: 'Emergency contact' });
    await type(contact.getByLabel('Name'), 'Rosa Santos');
    await type(contact.getByLabel('Contact number'), '+63 917 555 0144');
    await type(page.getByLabel('Requests (optional)'), 'We need a child seat');
    await tabTo(page.getByRole('checkbox', { name: /accept these terms/ }));
    await page.keyboard.press('Space');

    // A wrong code never stops a booking...
    await type(page.getByLabel('Promo code (optional)'), 'WRONG');
    await page.keyboard.press('Tab');
    await expect(page.getByText("This code isn't valid, or its promotion has ended.")).toBeVisible();
    await expect(page.getByText('₱5,000.00').last()).toBeVisible();

    // A mistake keeps everything that was typed...
    await press(page.getByRole('button', { name: 'Send booking' }));
    const number = page.getByLabel('Contact number', { exact: true }).first();
    await expect(number).toBeFocused();
    await expect(child.getByLabel('Last name')).toHaveValue('Santos');
    await check(page);
    await number.fill('+63 917 555 0101');
    await press(page.getByRole('button', { name: 'Send booking' }));

    await expect(page.getByRole('heading', { name: 'We have your booking' })).toBeInViewport();
    const reference = await page.getByText(/^[A-Z0-9]{8}$/).textContent();
    await page.reload();
    await expect(page.getByText(reference as string)).toBeVisible();
    await check(page);

    // They look after the booking themselves, after a code from their email...
    await press(page.getByRole('link', { name: 'See my booking' }));
    await expect(page.getByText('M•••')).toHaveCount(0);
    await expect(page.getByText('S•••').first()).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Email me a code' }));
    await expect(page.getByText('The code is on its way.')).toBeVisible();
    await type(page.getByLabel('Code from the email'), '12');
    await press(page.getByRole('button', { name: 'Open my booking' }));
    await expect(page.getByText("That code isn't right.")).toBeVisible();
    await check(page);
    await page.getByLabel('Code from the email').fill(emailedCode(reference as string));
    await press(page.getByRole('button', { name: 'Open my booking' }));
    await expect(page.getByRole('heading', { name: '2 guests, ₱5,000.00 in all' })).toBeVisible();
    await check(page);

    await press(page.getByRole('link', { name: 'Edit Santos' }).first());
    await type(page.getByLabel('First name (optional)'), 'Maya');
    await check(page);
    await press(page.getByRole('button', { name: 'Save changes' }));
    await expect(page.getByText('Changes saved.')).toBeVisible();
    await expect(page.getByText('Maya Santos', { exact: true })).toBeVisible();

    await press(page.getByRole('link', { name: 'Add a guest' }));
    await expect(page.getByRole('heading', { name: 'Add a guest' })).toBeVisible();
    await check(page);
    await press(page.getByRole('link', { name: `Back to booking ${reference}` }));

    await press(page.getByRole('link', { name: 'Ask for another date' }));
    await tabTo(page.getByRole('radio').first());
    await page.keyboard.press('Space');
    await check(page);
    await press(page.getByRole('button', { name: 'Send request' }));
    await expect(page.getByRole('heading', { name: 'You asked for another date' })).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Take back my request' }));

    await press(page.getByRole('link', { name: 'Cancel guests or the booking' }));
    await tabTo(page.getByLabel('Everyone'));
    await page.keyboard.press('Space');
    await type(page.getByLabel('Reason'), 'Our flight was cancelled');
    await check(page);
    await press(page.getByRole('button', { name: 'Cancel my booking' }));
    await expect(page.getByRole('heading', { name: 'Cancelled' })).toBeVisible();
    await check(page);

    await press(page.getByRole('button', { name: 'Close this booking' }));
    await expect(page.getByRole('heading', { name: 'Find your booking' })).toBeVisible();
    await check(page);
});

test('a visitor narrows the trips by kind and place', async ({ page }) => {
    await page.goto(COMPANY);
    await press(page.getByRole('button', { name: 'Snorkeling' }));
    await expect(page.getByRole('heading', { name: '1 trip you can book' })).toBeVisible();
    await check(page);
    await page.getByRole('combobox', { name: 'Place' }).selectOption('Bohol');
    await expect(page.getByRole('heading', { name: 'No trips found' })).toBeVisible();
    await press(page.getByRole('link', { name: 'Show all trips' }));
    await expect(page.getByRole('button', { name: 'Snorkeling', pressed: false })).toBeVisible();
});

test('a customer looks through the photos of a trip', async ({ page, browser }) => {
    const office = await browser.newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    await desk.goto(`${COMPANY}/packages`);
    const picture = await desk.screenshot();
    await press(desk.getByRole('link', { name: /Bohol Countryside/ }).first());

    for (const description of ['Hills at sunrise', 'A tarsier']) {
        await desk.locator('#photo').setInputFiles({ name: 'photo.png', mimeType: 'image/png', buffer: picture });
        await type(desk.locator('#photo_description'), description);
        await press(desk.getByRole('button', { name: 'Add photo' }));
        await expect(desk.getByRole('img', { name: description })).toBeVisible();
    }

    await page.goto(COMPANY);
    await press(page.getByRole('heading', { name: 'Bohol Countryside Day Tour' }).getByRole('link'));
    await check(page);
    const viewer = page.getByRole('dialog', { name: /^Photos of/ });
    await press(page.getByRole('button', { name: 'Hills at sunrise' }));
    await expect(viewer.getByText('1 of 2')).toBeVisible();
    await check(page);
    await page.keyboard.press('ArrowRight');
    await expect(viewer.getByRole('img', { name: 'A tarsier' })).toBeVisible();
    await press(viewer.getByRole('button', { name: 'Next photo' }));
    await expect(viewer.getByText('1 of 2')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(viewer).toBeHidden();
    await expect(page.getByRole('button', { name: 'Hills at sunrise' })).toBeFocused();

    for (const description of ['Hills at sunrise', 'A tarsier']) {
        await confirm(desk.getByRole('button', { name: 'Remove' }).first(), 'Remove');
        await expect(desk.getByRole('alertdialog')).toHaveCount(0);
        await expect(desk.getByRole('img', { name: description })).toHaveCount(0);
    }

    await office.close();
});

// One question for both, because a connection can only start a few conversations in an hour...
test('a customer and the office chat, and an Admin deletes it', async ({ page, browser }) => {
    const email = `hiroshi-${suffix()}@example.com`;
    const subject = `A birthday on the boat, ${suffix()}`;
    await page.goto(COMPANY);
    const menu = page.getByRole('button', { name: 'Menu' });

    if (await menu.isVisible()) {
        await press(menu);
        await check(page);
    }

    await press(page.getByRole('navigation').getByRole('link', { name: /^(Contact|Chat with us)$/ }));
    await expect(page.getByRole('heading', { name: 'Contact us' })).toBeVisible();
    await check(page);
    await type(page.getByLabel('Your name'), 'Hiroshi Tanaka');
    await type(page.getByLabel('Email address'), email);
    await type(page.getByLabel('What is it about?'), subject);
    await type(page.getByLabel('Your message'), 'Can we bring a cake?');
    await press(page.getByRole('button', { name: 'Send message' }));
    await expect(page.getByText('We got your message.')).toBeVisible();
    await expect(page.getByText('Can we bring a cake?')).toBeVisible();
    await check(page);

    const office = await browser.newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    await desk.goto(`${COMPANY}/messages`);
    await press(desk.getByRole('link', { name: subject }));
    await type(desk.getByLabel('Private note'), 'Tell the crew.');
    await press(desk.getByRole('button', { name: 'Add note' }));
    await expect(desk.getByText('Tell the crew.')).toBeVisible();
    await type(desk.getByLabel('Answer'), 'Yes, and we have a knife.');
    await press(desk.getByRole('button', { name: 'Send answer' }));
    await expect(desk.getByText('Yes, and we have a knife.')).toBeVisible();
    await check(desk);

    // Neither page is opened again, so both read what is new by themselves...
    await expect(page.getByText('Yes, and we have a knife.')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByRole('heading', { name: 'Someone is here now' })).toBeVisible();
    await expect(page.getByText('Tell the crew.')).toHaveCount(0);
    await type(page.getByLabel('Your message'), 'Great, thank you!');
    await press(page.getByRole('button', { name: 'Send message' }));
    await expect(desk.getByText('Great, thank you!')).toBeVisible({ timeout: 15_000 });

    await press(desk.getByRole('button', { name: 'Mark as resolved' }));
    await expect(desk.getByRole('button', { name: 'Reopen' })).toBeVisible();
    await check(desk);
    await office.close();

    await press(page.getByRole('button', { name: 'Close this conversation' }));
    await expect(page.getByRole('heading', { name: 'Open your conversation' })).toBeVisible();
    await check(page);
    await page.goto(emailedLink('/conversations/'));
    await expect(page.getByText('Great, thank you!')).toBeVisible();

    const admin = await browser.newContext({ storageState: session('admin') });
    const settings = await admin.newPage();
    await settings.goto(`${COMPANY}/settings`);
    await press(settings.getByRole('link', { name: /^Guests' details/ }));
    await type(settings.getByRole('searchbox'), email);
    await settings.keyboard.press('Enter');
    await expect(settings.getByRole('link', { name: subject })).toBeVisible();
    await check(settings);
    await confirm(settings.getByRole('button', { name: 'Delete details' }), 'Delete details');
    await expect(settings.getByText('Deleted the details in 0 bookings and 1 conversation.')).toBeVisible();
    await settings.goto(`${COMPANY}/settings/guest-details?search=${email}`);
    await expect(settings.getByText(/^Nothing is kept under/)).toBeVisible();
    await check(settings);
    await admin.close();

    // The customer's own page has nothing to show either...
    await page.goto(`${COMPANY}/conversation`);
    await expect(page.getByText('Great, thank you!')).toHaveCount(0);
});

test('a guest reviews a trip and the office answers', async ({ page, browser }) => {
    const office = await browser.newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    await desk.goto(`${COMPANY}/emails?show=failed`);
    await press(desk.getByRole('button', { name: /^Send again: How was/ }).first());
    await expect(desk.getByText('Sent').or(desk.getByRole('status')).first()).toBeVisible();

    const words = `Worth every peso, said the ${suffix()}.`;
    await page.goto(emailedLink('/reviews/'));
    await expect(page.getByRole('heading', { level: 1, name: /^How was/ })).toBeVisible();
    await check(page);
    await tabTo(page.getByRole('radio', { name: /^1 of 5/ }));
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    await expect(page.getByRole('radio', { name: /^4 of 5/ })).toBeChecked();
    await type(page.getByLabel(/^What should other travellers know/), words);
    await type(page.getByLabel('Name to show'), 'Camille');
    await press(page.getByRole('button', { name: 'Publish my review' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Your review' })).toBeVisible();
    await check(page);

    await desk.goto(`${COMPANY}/guest-reviews`);
    const review = desk.getByRole('listitem').filter({ hasText: words });
    await press(review.getByRole('button', { name: /^Reply/ }));
    await type(review.getByLabel('Your reply'), 'Come back soon!');
    await press(review.getByRole('button', { name: 'Save reply' }));
    await expect(review.getByText('Come back soon!')).toBeVisible();
    await check(desk);

    const link = page.url();
    await page.goto(`${COMPANY}/reviews`);
    await expect(page.getByRole('listitem').filter({ hasText: words })).toContainText('Come back soon!');

    await press(review.getByRole('button', { name: /^Take off the site/ }));
    const dialog = desk.getByRole('alertdialog');
    await tabTo(dialog.getByRole('radio').first());
    await desk.keyboard.press('Space');
    await check(desk);
    await press(dialog.getByRole('button', { name: 'Take off the site' }));
    await expect(review.getByText('Off the site: offensive words')).toBeVisible();
    await office.close();
    await page.reload();
    await expect(page.getByText(words)).toHaveCount(0);

    await page.goto(link);
    await expect(page.getByText('We took this review off the site.')).toBeVisible();
    await confirm(page.getByRole('button', { name: 'Delete it' }), 'Delete review');
    await expect(page.getByRole('heading', { level: 1, name: /^How was/ })).toBeVisible();
});

test('a customer picks a day on the calendar and books for the group', async ({ page, browser }) => {
    await page.goto(COMPANY);
    await press(page.getByRole('link', { name: /per guest, \d+ seats left/ }).first());
    await expect(page.locator('[aria-current="date"]')).toHaveCount(1);
    await expect(page.getByRole('heading', { level: 2, name: /^\d trips? from / })).toBeVisible();
    await check(page);

    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    const card = page.getByRole('complementary', { name: 'Book this trip' });
    const day = page.getByRole('button', { name: /per guest, \d+ seats left$/ }).last();
    await press(day);
    await expect(day).toHaveAttribute('aria-pressed', 'true');
    await press(card.getByRole('button', { name: 'One more: guests' }));
    // A day can have a price of its own...
    const price = Number(/₱\s?([\d,]+)/.exec((await day.textContent())!)![1].replace(',', ''));
    await expect(card.getByText(`₱${price.toLocaleString('en-PH')} × 2 guests`)).toBeVisible();
    await expect(card.getByText(`₱${(price * 2).toLocaleString('en-PH')}`)).toBeVisible();
    await check(page);
    await press(card.getByRole('link', { name: /for 2 guests$/ }));
    await expect(page.getByRole('heading', { name: 'Book Panglao Island Hopping' })).toBeVisible();
    await expect(page.getByLabel('Birthday')).toHaveCount(2);

    // They book, pay online and have their seats at once...
    for (const [index, name] of ['Lim', 'Lim'].entries()) {
        await type(page.getByLabel('Last name').nth(index), name);
        await tabTo(page.getByLabel('Birthday').nth(index));
        await page.keyboard.type('05041990');
        await tabTo(page.getByLabel('Nationality').nth(index));
        await page.keyboard.type('Philippines');

        if (index === 0) {
            await type(page.getByLabel('Email', { exact: true }).first(), `lim-${suffix()}@example.com`);
            await type(page.getByLabel('Contact number', { exact: true }).first(), '+63 917 555 0101');
            await type(page.getByLabel('Address').first(), '12 Mabini Street, Cebu City');
        }
    }

    const contact = page.getByRole('group', { name: 'Emergency contact' });
    await type(contact.getByLabel('Name'), 'Rosa Lim');
    await type(contact.getByLabel('Contact number'), '+63 917 555 0144');
    await tabTo(page.getByRole('checkbox', { name: /accept these terms/ }));
    await page.keyboard.press('Space');
    await press(page.getByRole('button', { name: 'Send booking' }));
    await expect(page.getByRole('heading', { name: 'We have your booking' })).toBeVisible();
    await press(page.getByRole('link', { name: 'Pay now' }));
    await expect(page.getByRole('heading', { level: 1, name: /^Pay ₱/ })).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: /^Pay ₱[\d,.]+ online$/ }));
    await expect(page.getByRole('heading', { level: 1, name: 'Practice payment' })).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Go back without paying' }));
    await expect(page.getByText('We haven’t received a payment yet.', { exact: false })).toBeVisible();
    await press(page.getByRole('button', { name: /^Pay ₱[\d,.]+ online$/ }));
    await press(page.getByRole('button', { name: 'Pretend to pay' }));
    await expect(page.getByText('Thank you! We received your payment.')).toBeVisible();
    await expect(page.getByText('We have it').first()).toBeVisible();
    await check(page);

    // The office gives some of it back the way it came...
    const booking = /\/my-payment\/(\d+)/.exec(page.url())?.[1];
    const office = await browser.newContext({ storageState: session('manager') });
    const manager = await office.newPage();
    await manager.goto(`${COMPANY}/bookings/${booking}`);
    await press(manager.getByRole('button', { name: 'Add a refund' }));
    await expect(manager.getByRole('radio', { name: /^Send it back with Practice/ })).toBeChecked();
    await type(manager.getByLabel('Amount', { exact: true }), '100');
    await check(manager);
    await press(manager.getByRole('button', { name: 'Send the money back' }));
    await expect(manager.getByText('Given back: ₱100.00')).toBeVisible();

    // ...and sends the link for the rest in a chat.
    await page.goto(await manager.getByLabel('Link to pay').inputValue());
    await expect(page.getByRole('button', { name: /^Pay ₱[\d,.]+ online$/ })).toBeVisible();
    await office.close();
});

test('the office writes down what went back at the provider, and reads a dispute', async ({ browser }) => {
    const office = await browser.newContext({ storageState: session('manager') });
    const page = await office.newPage();
    await page.goto(`${COMPANY}/payments`);
    await press(page.getByRole('link', { name: /^Online payments/ }));
    await expect(page.getByRole('heading', { level: 1, name: 'Online payments' })).toBeVisible();
    await check(page);

    const waiting = page.getByRole('button', { name: /^Write it down/ });
    const before = await waiting.count();
    await press(waiting.first());
    await expect(page.getByText('Written down as a refund.')).toBeVisible();
    await expect(waiting).toHaveCount(before - 1);

    await press(page.getByRole('button', { name: /^Leave it/ }).first());
    await expect(page.getByRole('heading', { name: 'Leave it as it is?' })).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Keep it here' }));

    await press(page.getByRole('link', { name: /^₱1,800\.00, / }));
    await expect(page.getByRole('heading', { level: 1, name: 'Dispute of ₱1,800.00' })).toBeVisible();
    await expect(page.getByText(/^Answer before /)).toBeVisible();
    await check(page);
    await office.close();
});

test('a group books a whole boat, and the office moves it to another day', async ({ page, browser }) => {
    await page.goto(`${COMPANY}/boats`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await check(page);
    await press(page.getByRole('link', { name: 'MB Amihan' }).first());
    await expect(page.getByRole('heading', { level: 1, name: 'MB Amihan' })).toBeVisible();

    // The price follows the trip and the number of guests...
    const choice = page.getByRole('complementary', { name: 'Book this boat' });
    await expect(choice).toContainText('₱18,000');
    await page.getByRole('radio', { name: /Siquijor Long Weekend/ }).focus();
    await page.keyboard.press('Space');
    await expect(choice).toContainText('₱96,000');
    await press(page.getByRole('button', { name: 'Later days' }));
    const days = page.getByRole('table', { name: /^Free days in/ }).getByRole('button');
    const day = (await days.nth(4).getAttribute('aria-label'))!;
    await press(days.nth(4));
    await expect(days.nth(4)).toHaveAttribute('aria-pressed', 'true');
    await press(choice.getByRole('button', { name: /^One more/ }));
    await expect(choice).toContainText('₱104,500');
    await check(page);
    await press(choice.getByRole('link', { name: 'Book this boat' }));

    await expect(page.getByRole('heading', { level: 1, name: 'Book MB Amihan' })).toBeVisible();
    await expect(page.getByText('₱104,500').last()).toBeVisible();

    for (let left = 3; left > 0; left--) {
        await press(page.getByRole('button', { name: /^Remove/ }).last());
    }

    await type(page.getByLabel('Last name').first(), 'Vogel');
    await type(page.getByLabel('First name').first(), 'Lena');
    await tabTo(page.getByLabel('Birthday').first());
    await page.keyboard.type('05041990');
    await tabTo(page.getByLabel('Nationality').first());
    await page.keyboard.type('Germany');
    await type(page.getByLabel('Email', { exact: true }), `lena-${suffix()}@example.com`);
    await type(page.getByLabel('Contact number', { exact: true }).first(), '+63 917 555 0101');
    await type(page.getByLabel('Address').first(), '12 Mabini Street, Cebu City');
    const second = page.getByRole('group', { name: 'Guest 2' });
    await type(second.getByLabel('Last name'), 'Vogel');
    await tabTo(second.getByLabel('Birthday'));
    await page.keyboard.type('05041992');
    await tabTo(second.getByLabel('Nationality'));
    await page.keyboard.type('Germany');
    const contact = page.getByRole('group', { name: 'Emergency contact' });
    await type(contact.getByLabel('Name'), 'Rosa Santos');
    await type(contact.getByLabel('Contact number'), '+63 917 555 0144');
    await tabTo(page.getByRole('checkbox', { name: /accept these terms/ }));
    await page.keyboard.press('Space');
    // The price is for the boat, so it stays when fewer people come...
    await expect(page.getByText('₱96,000').last()).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Send booking' }));
    await expect(page.getByRole('heading', { name: 'We have your booking' })).toBeInViewport();
    const reference = (await page.getByText(/^[A-Z0-9]{8}$/).textContent())!;

    // Nobody else can choose those days now...
    await page.goto(`${COMPANY}/boats/mb-amihan?trip=siquijor-long-weekend`);
    await press(page.getByRole('button', { name: 'Later days' }));
    await expect(page.getByRole('button', { name: day, exact: true })).toHaveCount(0);

    const office = await browser.newPage({ storageState: session('manager') });
    await office.goto(`${COMPANY}/bookings?search=${reference}`);
    await press(office.locator('main table a').first());
    await expect(office.getByText('Whole boat').first()).toBeVisible();
    await check(office);
    await office.goto(COMPANY + (await office.locator('main a[href*="/departures/"]').first().getAttribute('href')));
    await check(office);
    await press(office.getByRole('button', { name: 'Change day and time' }));
    await check(office);
    await office.getByLabel('New day').fill(dayFromNow(suffix() === 'phone' ? 100 : 110));
    await press(office.getByRole('button', { name: 'Move the trip' }));
    await expect(office.getByText('The trip is on its new day.')).toBeVisible();

    // The office closes days, and opens them again...
    await office.goto(`${COMPANY}/vehicles`);
    await press(office.getByRole('link', { name: /^Days/ }).first());
    await expect(office.getByRole('heading', { level: 1, name: 'Days of MB Amihan' })).toBeVisible();
    await expect(office.getByText('New paint')).toBeVisible();
    await check(office);
    await office.close();
});

test('a guest books a private van and the way back, and the driver knows where to be', async ({ page, browser }) => {
    await page.goto(`${COMPANY}/vans`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await check(page);
    await press(page.getByRole('link', { name: 'Panglao Airport to Anda' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Panglao Airport to Anda' })).toBeVisible();
    await check(page);

    // A day shows its free times, and the time that someone chooses is the time they get...
    const choice = page.getByRole('complementary', { name: 'Book this ride' });
    // Two months on, so that these rides never come between the sample dates of other tests...
    await press(page.getByRole('button', { name: 'Later days' }));
    await press(page.getByRole('button', { name: 'Later days' }));
    const days = page.getByRole('table', { name: /^Free days in/ }).getByRole('button');
    const day = days.nth(suffix() === 'phone' ? 6 : 3);
    await press(day);
    await expect(day).toHaveAttribute('aria-pressed', 'true');
    const time = page.getByRole('radio', { name: '9:00 AM', exact: true });
    await time.focus();
    await page.keyboard.press('Space');
    await expect(choice).toContainText('pick-up at 9:00 AM');
    await press(choice.getByRole('button', { name: /^One more/ }));
    await expect(choice.getByRole('textbox')).toHaveValue('3');
    await expect(choice).toContainText('pick-up at 9:00 AM');
    await expect(choice).toContainText('₱4,500');
    const chosen = page.url();
    await check(page);
    await press(choice.getByRole('link', { name: 'Book this ride' }));

    await expect(page.getByText(/9:00 AM, 3 guests/)).toBeVisible();
    await type(page.getByLabel('Pick us up at'), 'Arrivals, under the blue sign');
    await type(page.getByLabel('Drop us off at'), 'Casa Mango, Anda');
    await type(page.getByLabel('Flight number'), 'PR 2773');
    await type(page.getByLabel('Last name'), 'Vogel');
    await type(page.getByLabel('First name'), 'Lena');
    await type(page.getByLabel('Email', { exact: true }), `lena-van-${suffix()}@example.com`);
    await type(page.getByLabel('Contact number'), '+63 917 555 0101');
    await tabTo(page.getByRole('checkbox', { name: /accept these terms/ }));
    await page.keyboard.press('Space');
    await check(page);
    await press(page.getByRole('button', { name: 'Send booking' }));
    await expect(page.getByRole('heading', { name: 'We have your booking' })).toBeInViewport();
    await expect(page.getByText('Casa Mango, Anda')).toBeVisible();
    await check(page);
    const reference = (await page.getByText(/^[A-Z0-9]{8}$/).textContent())!;

    // The way back turns the two places around...
    await press(page.getByRole('link', { name: 'Book the way back' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Anda to Panglao Airport' })).toBeVisible();
    await press(page.getByRole('button', { name: 'Later days' }));
    await press(page.getByRole('button', { name: 'Later days' }));
    await press(days.nth(suffix() === 'phone' ? 10 : 8));
    await page.getByRole('radio', { name: '1:00 PM', exact: true }).focus();
    await page.keyboard.press('Space');
    await press(choice.getByRole('link', { name: 'Book this ride' }));
    await expect(page.getByText('We filled in your details')).toBeVisible();
    await expect(page.getByLabel('Pick us up at')).toHaveValue('Casa Mango, Anda');
    await expect(page.getByLabel('Last name')).toHaveValue('Vogel');

    // Nobody else can have the only van at that time now...
    await page.goto(chosen);
    await expect(page.getByRole('radio').first()).toBeAttached();
    await expect(time).toHaveCount(0);

    const office = await browser.newPage({ storageState: session('manager') });
    await office.goto(`${COMPANY}/bookings?search=${reference}`);
    await press(office.locator('main table a').first());
    await expect(office.getByText('Arrivals, under the blue sign').first()).toBeVisible();
    await check(office);
    await office.goto(COMPANY + (await office.locator('main a[href*="/departures/"]').first().getAttribute('href')));
    await expect(office.getByText('Private van', { exact: true })).toBeVisible();
    await check(office);
    await press(office.getByRole('button', { name: 'Change day and time' }));
    await office.getByLabel('New pick-up time').fill('16:00');
    await press(office.getByRole('button', { name: 'Move the ride' }));
    await expect(office.getByText(/4:00 PM/).first()).toBeVisible();

    // Someone calls for tomorrow...
    await office.goto(`${COMPANY}/ride-bookings/create`);
    await office.getByLabel('Ride', { exact: true }).selectOption({ index: 1 });
    await office.getByLabel('Day', { exact: true }).fill(dayFromNow(1));
    await office.getByLabel('Pick-up time').fill('10:00');
    await type(office.getByLabel('Last name'), 'Okafor');
    await type(office.getByLabel('Contact number'), '+63 917 555 0177');
    await type(office.getByLabel('Pick them up at'), 'Lobby of the Sea Star');
    await office.getByRole('radio', { name: /^Confirm/ }).focus();
    await office.keyboard.press('Space');
    await press(office.getByRole('button', { name: 'Save booking' }));
    await expect(office.getByText(/^Booking \w+ created\.$/)).toBeVisible();
    await office.goto(COMPANY + (await office.locator('main a[href*="/departures/"]').first().getAttribute('href')));
    const ride = office.url();
    await press(office.getByRole('button', { name: 'Choose staff' }));
    await office.getByRole('checkbox', { name: /Fe Fieldstaff/ }).focus();
    await office.keyboard.press('Space');
    await press(office.getByRole('button', { name: 'Save staff' }));
    await expect(office.getByText(/^Staff saved/)).toBeVisible();

    const driver = await browser.newPage({ storageState: session('field') });
    await driver.goto(`${COMPANY}/portal`);
    await expect(driver.getByText('Lobby of the Sea Star')).toBeVisible();
    await expect(driver.getByRole('link', { name: 'Call +63 917 555 0177' })).toHaveAttribute(
        'href',
        'tel:+639175550177',
    );
    await check(driver);
    await press(driver.getByRole('link', { name: /^Anda to Panglao Airport/ }));
    await expect(driver.getByRole('heading', { level: 1, name: 'Check in' })).toBeVisible();
    await expect(driver.getByText('Lobby of the Sea Star')).toBeVisible();
    await check(driver);
    await driver.close();

    // The van is free again after a cancelled ride...
    await office.goto(ride);
    await press(office.getByRole('button', { name: 'Cancel departure' }));
    await type(office.getByLabel('Reason'), 'The road is closed.');
    await press(office.getByRole('alertdialog').getByRole('button', { name: 'Cancel departure' }));
    await expect(office.getByText('Cancelled. Reason: The road is closed.')).toBeVisible();
    await office.close();
});

test('a customer waits for seats on a full date', async ({ page }) => {
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    const full = page.getByRole('button', { name: /, Full$/ });

    while ((await full.count()) === 0) {
        await press(page.getByRole('button', { name: /^Later dates/ }));
    }

    await press(full.first());
    await check(page);
    await press(page.getByRole('link', { name: /^Tell me when seats are free on/ }));
    await expect(page.getByRole('heading', { level: 1, name: 'Tell me when seats are free' })).toBeVisible();
    await check(page);
    await type(page.getByLabel('Email address'), `${suffix()}@example.com`);
    await press(page.getByRole('button', { name: 'Tell me' }));
    await expect(page.getByRole('heading', { level: 1, name: "We'll write to you" })).toBeVisible();
    await check(page);

    const office = await page
        .context()
        .browser()!
        .newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    const departure = page.url().split('/').at(-1);
    await desk.goto(`${COMPANY}/departures/${departure}/guests`);
    await check(desk);
    const entry = desk.getByRole('listitem').filter({ hasText: `${suffix()}@example.com` });
    await confirm(entry.getByRole('button', { name: 'Remove' }), 'Remove');
    // While the question is open, the list behind it is hidden and seems empty...
    await expect(desk.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(entry).toHaveCount(0);
    await office.close();
});

test('someone asks to hear when a planned trip has a date', async ({ page }, { project }) => {
    await page.goto(COMPANY);
    const planned = page.getByRole('region', { name: 'Coming later' });
    await expect(planned).toContainText('Planned for next April');
    await check(page);
    await planned.getByRole('link', { name: 'Batanes in Six Days' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Batanes in Six Days' })).toBeVisible();
    await check(page);

    const email = `planner.${project.name}@example.com`;
    await type(page.getByLabel('Email address'), email);
    await press(page.getByRole('button', { name: 'Tell me the date' }));
    await expect(page.getByRole('status')).toContainText(`We'll write to ${email}`);
    await check(page);
});

test('a group asks for a trip of its own and gets a link to book it', async ({ page, browser }) => {
    const group = `Reunion ${suffix()}`;
    await page.goto(`${COMPANY}/tours/panglao-island-hopping`);
    await press(page.getByRole('link', { name: 'Ask for a private trip' }));
    await expect(page.getByRole('heading', { level: 1, name: 'A trip for only your group' })).toBeVisible();
    await check(page);
    await type(page.getByLabel('How many of you?'), '14');
    await type(page.getByLabel('Your name'), group);
    await type(page.getByLabel('Email address'), 'reunion@example.com');
    await press(page.getByRole('button', { name: 'Ask for this trip' }));
    await expect(page.getByText('Group: 14 guests')).toBeVisible();

    const office = await browser.newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    await desk.goto(`${COMPANY}/messages?search=${encodeURIComponent(group)}`);
    await press(desk.getByRole('link', { name: 'Private trip for 14 guests: Panglao Island Hopping' }));
    await check(desk);
    await press(desk.getByRole('link', { name: 'Plan this trip' }));
    await expect(desk.getByRole('checkbox', { name: 'Private trip' })).toBeChecked();
    await desk.getByLabel('Date', { exact: true }).fill(dayFromNow(60));
    await desk.getByLabel('Decision date').fill(dayFromNow(60));
    await type(desk.getByLabel('Price per guest on this date (optional)'), '1500');
    await check(desk);
    await press(desk.getByRole('button', { name: 'Save as draft' }));
    await confirm(desk.getByRole('button', { name: 'Schedule' }), 'Schedule');
    const link = await desk.getByRole('textbox', { name: 'Link', exact: true }).inputValue();
    await check(desk);
    await office.close();

    await page.goto(link);
    await expect(page.getByText(/^A private trip for your group/)).toBeVisible();
    await check(page);
    await page.goto(link.split('?')[0]);
    await expect(page.getByRole('heading', { name: 'Book Panglao Island Hopping' })).toHaveCount(0);
});

test('a guest shows a ticket and signs the waiver', async ({ page, browser }) => {
    const office = await browser.newContext({ storageState: session('manager') });
    const desk = await office.newPage();
    await desk.goto(`${COMPANY}/bookings?show=confirmed&search=Santos`);
    await press(desk.locator('main table a').first());
    await press(desk.getByRole('button', { name: /^Send confirmation/ }));
    await press(desk.getByRole('alertdialog').getByRole('button', { name: /^Send/ }));
    await expect(desk.getByRole('button', { name: 'Send confirmation again' })).toBeVisible();
    await office.close();

    await page.goto(emailedLink('/my-ticket/'));
    await expect(page.getByRole('heading', { level: 1, name: 'Your ticket' })).toBeVisible();
    await check(page);
    const reference = (await page.getByAltText(/^Code of booking/).getAttribute('alt'))!.split(' ').at(-1)!;

    await press(page.getByRole('link', { name: 'Read and sign' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Read and sign' })).toBeVisible();

    // Each screen size signs for one of the two guests, and the last one is chosen already...
    const guest = page.getByRole('group', { name: 'Who are you signing for?' }).getByRole('checkbox').first();

    if (!(await guest.isChecked())) {
        await tabTo(guest);
        await page.keyboard.press('Space');
    }

    await type(page.getByLabel('Your full name'), 'Maria Santos');
    await tabTo(page.getByRole('checkbox', { name: /^I have read this/ }));
    await page.keyboard.press('Space');
    await check(page);
    await press(page.getByRole('button', { name: 'Sign' }));
    await expect(page.getByText(/signed by Maria Santos on/).first()).toBeVisible();
    await check(page);

    const tour = await browser.newContext({ storageState: session('field') });
    const guide = await tour.newPage();
    await guide.goto(`${COMPANY}/tickets/${reference}`);
    await expect(guide.getByRole('heading', { level: 1, name: `Ticket ${reference}` })).toBeVisible();
    await check(guide);
    await type(guide.getByLabel('Another ticket'), 'nothing');
    await press(guide.getByRole('button', { name: 'Check' }));
    await expect(guide.getByText('We have no booking with this reference.')).toBeVisible();
    await tour.close();
});

test('a guest pays, and the office accepts it', async ({ page, browser }) => {
    const admin = await (await browser.newContext({ storageState: session('admin') })).newPage();
    const wallet = `Wallet ${suffix()}`;
    await admin.goto(`${COMPANY}/settings/payments`);
    await press(admin.getByRole('button', { name: 'Add another' }));
    await type(admin.getByLabel('Bank or e-wallet'), wallet);
    await type(admin.getByLabel('Account or mobile number'), '0917 555 0144');
    await admin
        .getByLabel('QR code (optional)')
        .setInputFiles({ name: 'code.png', mimeType: 'image/png', buffer: PICTURE });
    await check(admin);
    await press(admin.getByRole('button', { name: 'Add', exact: true }));
    await expect(admin.getByText('Added. Guests see it when they pay.')).toBeVisible();
    await press(admin.getByRole('link', { name: `Change ${wallet}` }));
    await type(admin.getByLabel('Note to guests (optional)'), 'Send it as a gift.');
    await check(admin);
    await press(admin.getByRole('button', { name: 'Save' }));
    await expect(admin.getByText('Changes saved.')).toBeVisible();

    const desk = await (await browser.newContext({ storageState: session('manager') })).newPage();
    await desk.goto(`${COMPANY}/bookings?show=confirmed&search=Santos`);
    await press(desk.locator('main table a').first());
    const link = (await desk.getByRole('link', { name: 'See what the guest sees' }).getAttribute('href'))!;

    await page.goto(link);
    await expect(page.getByRole('heading', { level: 1, name: /^Pay ₱/ })).toBeVisible();
    await press(page.getByRole('button', { name: 'Send the money yourself instead' }));
    await tabTo(page.getByRole('radio', { name: 'GCash' }));

    while (!(await page.getByRole('radio', { name: wallet }).isChecked())) {
        await page.keyboard.press('ArrowRight');
    }

    await expect(page.getByText('Send it as a gift.')).toBeVisible();
    await check(page);
    await page
        .getByLabel('Picture of the receipt')
        .setInputFiles({ name: 'receipt.png', mimeType: 'image/png', buffer: PICTURE });
    const number = `REF ${suffix()} 1`;
    await type(page.getByLabel('Or its number'), number);
    const amount = page.getByLabel('How much you sent');
    await tabTo(amount);
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.insertText('10');
    await press(page.getByRole('button', { name: 'I have paid' }));
    await expect(page.getByText('Thank you! We check it and email you.')).toBeVisible();
    await expect(page.getByText('We are checking it').first()).toBeVisible();
    await check(page);

    await desk.goto(`${COMPANY}/payments`);
    const row = desk.getByRole('listitem').filter({ hasText: number });
    await expect(row.getByAltText(/^Receipt for ₱10\.00/)).toBeVisible();
    await check(desk);
    await confirm(row.getByRole('button', { name: 'Accept' }), 'Accept');
    await expect(desk.getByText('Payment accepted, and the guest hears about it.')).toBeVisible();
    await page.reload();
    await expect(page.getByText('We have it').first()).toBeVisible();

    // Money handed over at the office...
    await press(desk.getByRole('listitem').filter({ hasText: number }).getByRole('link').last());
    await press(desk.getByRole('button', { name: 'Add a payment' }));
    await tabTo(desk.getByLabel('Amount'));
    await desk.keyboard.press('ControlOrMeta+a');
    await desk.keyboard.insertText(suffix() === 'phone' ? '20' : '30');
    await check(desk);
    await press(desk.getByRole('button', { name: 'Save payment' }));
    await expect(desk.getByText('Payment added.')).toBeVisible();
    await press(admin.getByRole('link', { name: 'Change the keys' }));
    await expect(admin.getByLabel('Secret key')).toBeVisible();
    await check(admin);
    await tabTo(admin.getByRole('radio', { name: 'PayMongo' }));

    while (!(await admin.getByRole('radio', { name: 'Practice' }).isChecked())) {
        await admin.keyboard.press('ArrowDown');
    }

    await press(admin.getByRole('button', { name: 'Save' }));
    await expect(admin.getByText('It works. Guests can pay online now.')).toBeVisible();
    await press(admin.getByRole('button', { name: `Hide ${wallet} from guests` }));
    await expect(admin.getByText(`Guests don't see ${wallet} any more.`)).toBeVisible();
});

test('someone buys a gift voucher, and a guest pays with it', async ({ page, browser }) => {
    const buyer = `Ben ${suffix()}`;
    await page.goto(COMPANY);
    await press(page.getByRole('link', { name: 'Gift vouchers' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Give a trip' })).toBeVisible();
    await tabTo(page.getByRole('radio', { name: '₱2,500' }));

    while (!(await page.getByRole('radio', { name: 'Another amount' }).isChecked())) {
        await page.keyboard.press('ArrowRight');
    }

    await type(page.getByLabel('Amount', { exact: true }), '100');
    await type(page.getByLabel('Their name (optional)'), 'Lola Ines');
    await type(page.getByLabel('A few words from you (optional)'), 'Happy birthday!');
    await type(page.getByLabel('Your name'), buyer);
    await type(page.getByLabel('Your email address'), `ben-${suffix()}@example.com`);
    await press(page.getByRole('button', { name: 'Go on to pay' }));
    await expect(page.getByText('Choose an amount from ₱500 to ₱100,000.')).toBeVisible();
    const amount = page.getByLabel('Amount', { exact: true });
    await expect(amount).toBeFocused();
    await check(page);
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.insertText('6000');
    await press(page.getByRole('button', { name: 'Go on to pay' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Pay ₱6,000' })).toBeVisible();
    await check(page);

    // They change their mind about paying online...
    await press(page.getByRole('button', { name: /^Pay ₱[\d,.]+ online$/ }));
    await press(page.getByRole('button', { name: 'Go back without paying' }));
    await expect(page.getByText('We haven’t received a payment yet.', { exact: false })).toBeVisible();
    await press(page.getByRole('button', { name: 'Send the money yourself instead' }));
    const number = `GIFT ${suffix()} 1`;
    await type(page.getByLabel('Or its number'), number);
    await check(page);
    await press(page.getByRole('button', { name: 'I have paid' }));
    await expect(page.getByRole('heading', { level: 1, name: 'We’re checking your payment' })).toBeVisible();
    await check(page);

    const desk = await (await browser.newContext({ storageState: session('manager') })).newPage();
    await desk.goto(`${COMPANY}/payments`);
    const row = desk.getByRole('listitem').filter({ hasText: number });
    await check(desk);
    await confirm(row.getByRole('button', { name: 'Accept' }), 'Accept');
    await expect(desk.getByText('Accepted. The buyer gets the voucher by email.')).toBeVisible();
    await expect(row).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole('heading', { level: 1, name: 'Your gift voucher' })).toBeVisible();
    const code = (await page.getByText(/^[A-Z0-9]{4}-[A-Z0-9]{4}-[A-Z0-9]{4}$/).textContent())!;
    await check(page);

    // Lola Ines has a booking already...
    await desk.goto(`${COMPANY}/bookings/create`);
    await press(desk.getByRole('link', { name: /Bohol Countryside Day Tour/ }).first());
    await type(desk.getByLabel('Last name'), `Ines ${suffix()}`);
    await type(desk.getByLabel('Contact number'), '+63 917 555 0144');
    await choose(desk.getByLabel('Where it came from'), 'Phone call');
    await press(desk.getByRole('button', { name: 'Hold seats' }));
    await expect(desk.getByRole('heading', { name: /^Booking [A-Z0-9]{8}$/ })).toBeVisible();
    await page.goto(await desk.getByLabel('Link to pay').inputValue());
    await type(page.getByLabel('Code on the voucher'), 'ABCD-EFGH-JKLM');
    await press(page.getByRole('button', { name: 'Use this voucher' }));
    await expect(page.getByLabel('Code on the voucher')).toBeFocused();
    await check(page);
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.insertText(code.toLowerCase());
    await press(page.getByRole('button', { name: 'Use this voucher' }));
    await expect(page.getByText(/^Thank you! Your gift voucher paid ₱[\d,.]+\.$/)).toBeVisible();
    await expect(page.getByRole('heading', { level: 1, name: 'Everything is paid' })).toBeVisible();
    await check(page);

    // Some of it goes back onto the voucher, and there is no way to hand it out as cash...
    await desk.reload();
    await press(desk.getByRole('button', { name: 'Add a refund' }));
    await expect(desk.getByText('Put it back on the gift voucher.', { exact: false })).toBeVisible();
    await type(desk.getByLabel('Amount', { exact: true }), '500');
    await check(desk);
    await press(desk.getByRole('button', { name: 'Put it back' }));
    await expect(desk.getByText('Given back: ₱500.00')).toBeVisible();

    // The office finds the voucher by its code, which stays out of the address...
    await desk.goto(`${COMPANY}/vouchers`);
    await check(desk);
    await type(desk.getByLabel('Name, email, number or code'), code);
    await desk.keyboard.press('Enter');
    await expect(desk.getByRole('heading', { level: 1, name: /^Voucher GV-/ })).toBeVisible();
    expect(desk.url()).toMatch(/\/vouchers\/\d+$/);
    await expect(desk.getByRole('heading', { name: 'What it paid for' })).toBeVisible();
    await check(desk);

    await page.goto(`${COMPANY}/gift-vouchers`);
    await type(page.getByLabel('Code on the voucher'), code);
    await press(page.getByRole('button', { name: 'See what is left' }));
    await expect(page.getByText(/^₱[\d,.]+ is left on this voucher\. It never expires\.$/)).toBeVisible();
});

test('a guest asks for an invoice, and the office adds its number', async ({ page, browser }) => {
    const desk = await (await browser.newContext({ storageState: session('manager') })).newPage();
    await desk.goto(`${COMPANY}/bookings/create`);
    // A trip of its own, because the guests on every date of Bohol end up on the first one...
    await press(desk.getByRole('link', { name: /Siquijor Long Weekend/ }).last());
    const lastName = `Lim ${suffix()}`;
    await type(desk.getByLabel('Last name'), lastName);
    await type(desk.getByLabel('Contact number'), '+63 917 555 0177');
    await type(desk.getByLabel('Email'), `lim-${suffix()}@example.com`);
    await choose(desk.getByLabel('Where it came from'), 'Phone call');
    await press(desk.getByRole('button', { name: 'Hold seats' }));
    const title = await desk.getByRole('heading', { name: /^Booking [A-Z0-9]{8}$/ }).textContent();
    const reference = title!.replace('Booking ', '');
    await expect(desk.getByRole('link', { name: 'See the payment receipt' })).toHaveCount(0);
    await press(desk.getByRole('button', { name: 'Add a payment' }));
    await press(desk.getByRole('button', { name: 'Save payment' }));
    await expect(desk.getByText('Payment added.')).toBeVisible();

    await page.goto(`${COMPANY}/my-booking?reference=${reference}`);
    await type(page.getByLabel('Last name'), lastName);
    await page.keyboard.press('Enter');
    await press(page.getByRole('button', { name: 'Email me a code' }));
    await expect(page.getByText('The code is on its way.')).toBeVisible();
    await type(page.getByLabel('Code from the email'), emailedCode(reference));
    await press(page.getByRole('button', { name: 'Open my booking' }));
    await expect(page.getByRole('heading', { name: 'Receipt and invoice' })).toBeVisible();
    await press(page.getByRole('button', { name: 'Ask for an invoice' }));
    await type(page.getByLabel('Name on the invoice'), `Lim Trading ${suffix()}`);
    await type(page.getByLabel('Address', { exact: true }), '5 Ayala Avenue, Makati');
    await type(page.getByLabel('TIN, or tax number abroad (optional)'), '987 654 321');
    await check(page);
    await press(page.getByRole('button', { name: 'Send to the company' }));
    await expect(page.getByText('TIN 987-654-321-00000')).toBeVisible();
    await check(page);

    await press(page.getByRole('link', { name: 'Open your payment receipt' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Payment receipt' })).toBeVisible();
    await expect(page.getByText('THIS DOCUMENT IS NOT VALID FOR CLAIM OF INPUT TAX.')).toBeVisible();
    await expect(page.getByText('This is not an invoice.', { exact: false })).toBeVisible();
    await expect(page.getByText(`Lim Trading ${suffix()}`)).toBeVisible();
    await check(page);
    await page.emulateMedia({ media: 'print' });
    await expect(page.getByRole('button', { name: 'Print or save as PDF' })).toBeHidden();
    await page.emulateMedia({ media: 'screen' });

    // Whoever asked is at the top of the list, before the trip has left...
    await desk.goto(`${COMPANY}/invoices`);
    await press(desk.getByRole('link', { name: `Lim Trading ${suffix()}` }));
    const invoice = desk.getByRole('region', { name: 'Invoice' });
    await expect(invoice.getByText('TIN 987-654-321-00000')).toBeVisible();
    await press(invoice.getByRole('button', { name: 'Add its number' }));
    // The sample data has this one already...
    await type(invoice.getByLabel('Number on the invoice'), '0417');
    await press(invoice.getByRole('button', { name: 'Save invoice number' }));
    await expect(
        invoice.getByText(/^Invoice 0417 is already on booking [A-Z0-9]{8}\. Check the number\.$/),
    ).toBeVisible();
    await expect(invoice.getByLabel('Number on the invoice')).toBeFocused();
    await check(desk);
    await desk.keyboard.press('ControlOrMeta+a');
    await desk.keyboard.insertText(`SI-${suffix()}`);
    await press(invoice.getByRole('button', { name: 'Save invoice number' }));
    await expect(desk.getByText('Invoice added.')).toBeVisible();
    await expect(invoice.getByText('Written.', { exact: true })).toBeVisible();
    await check(desk);

    await page.reload();
    await expect(page.getByText(`The invoice for this booking is number SI-${suffix()}.`)).toBeVisible();
    await page.goto(`${COMPANY}/my-booking`);
    await expect(page.getByText(`We wrote invoice SI-${suffix()}`, { exact: false })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Change the name' })).toHaveCount(0);

    // Someone typed it wrong, and then it turns out that none is needed...
    await confirm(invoice.getByRole('button', { name: 'Take off' }), 'Take off');
    await expect(desk.getByText('Invoice taken off this booking.')).toBeVisible();
    await press(invoice.getByRole('button', { name: 'None needed' }));
    await type(desk.getByLabel('Reason'), 'On the invoice of the agency');
    await press(desk.getByRole('alertdialog').getByRole('button', { name: 'None needed' }));
    await expect(invoice.getByText('None needed: On the invoice of the agency')).toBeVisible();
    await press(invoice.getByRole('button', { name: 'It needs one after all' }));
    await expect(invoice.getByText('Not written yet.', { exact: false })).toBeVisible();
});

test('an admin shows the certificate of the company on its site', async ({ page, browser }) => {
    const admin = await (await browser.newContext({ storageState: session('admin') })).newPage();
    await admin.goto(`${COMPANY}/settings`);
    await press(admin.getByRole('link', { name: /^Tax and receipts/ }));
    const number = admin.getByLabel('TIN', { exact: true });
    await tabTo(number);
    await admin.keyboard.press('ControlOrMeta+a');
    await admin.keyboard.insertText('12');
    await press(admin.getByRole('button', { name: 'Save tax details' }));
    await expect(number).toBeFocused();
    await check(admin);
    await admin.keyboard.press('ControlOrMeta+a');
    await admin.keyboard.insertText('123456789');
    await press(admin.getByRole('button', { name: 'Save tax details' }));
    await expect(admin.getByText('Tax details saved.')).toBeVisible();
    await expect(number).toHaveValue('123-456-789-00000');
    await admin
        .getByLabel(/^(Picture of the certificate|Use another picture)$/)
        .setInputFiles({ name: 'certificate.png', mimeType: 'image/png', buffer: PICTURE });
    await press(admin.getByRole('button', { name: 'Save certificate' }));
    await expect(admin.getByText('Certificate saved. Your site shows it now.')).toBeVisible();
    await check(admin);

    await page.goto(COMPANY);
    await press(page.getByRole('link', { name: 'Our registration' }));
    await expect(page.getByRole('img', { name: /^BIR Certificate of Registration/ })).toBeVisible();
    await expect(page.getByText('Red Carabao Travel and Tours', { exact: true })).toBeVisible();
    await check(page);
});

test('the office sells a gift voucher and gives the money back', async ({ browser }) => {
    const desk = await (await browser.newContext({ storageState: session('manager') })).newPage();
    await desk.goto(`${COMPANY}/vouchers`);
    await press(desk.getByRole('link', { name: 'Sell a voucher' }));
    await type(desk.getByLabel('Amount'), suffix() === 'phone' ? '1200' : '1300');
    await type(desk.getByLabel('Name (optional)', { exact: true }), `Counter ${suffix()}`);
    await press(desk.getByRole('button', { name: 'Sell this voucher' }));
    await expect(desk.getByText('Sold. Open the voucher to print it.')).toBeVisible();
    await press(desk.getByRole('button', { name: 'Give the money back' }));
    await expect(desk.getByLabel('Sent by')).toHaveText('Cash');
    await check(desk);
    await press(desk.getByRole('button', { name: 'I sent it back' }));
    await expect(desk.getByText("Written down. The voucher doesn't work any more.")).toBeVisible();
    await expect(desk.getByText('Money returned').first()).toBeVisible();
    await check(desk);
});

test("guests' emails come from the company's own address", async ({ browser }) => {
    const service = createServer((visitor) => {
        let isEmail = false;
        const lines = createInterface(visitor);
        lines.on('line', (line) => {
            if (isEmail && line !== '.') {
                return;
            }

            isEmail = line === 'DATA';
            visitor.write(isEmail ? '354 go on\r\n' : line.startsWith('EHLO') ? '250 AUTH PLAIN\r\n' : '235 fine\r\n');
        });
        visitor.write('220 hello\r\n');
    });
    await new Promise<void>((resolve) => service.listen(0, '127.0.0.1', resolve));

    const page = await (await browser.newContext({ storageState: session('admin') })).newPage();
    await page.goto(`${COMPANY}/settings`);
    await press(page.getByRole('link', { name: /^Your email service/ }));
    await expect(page.getByLabel('App password')).toBeVisible();
    await check(page);
    await tabTo(page.getByRole('radio', { name: 'Gmail' }));
    await page.keyboard.press('ArrowDown');
    await type(page.getByLabel('Send emails from'), 'trips@example.com');
    await type(page.getByLabel('Server'), 'smtp example');
    await type(page.getByLabel('Password'), 'correct horse');
    await press(page.getByRole('button', { name: 'Save and send a test email' }));
    await expect(page.getByLabel('Server')).toBeFocused();
    await check(page);
    await page.getByLabel('Server').fill('localhost');
    await page.getByLabel('Port').fill(String((service.address() as AddressInfo).port));
    await press(page.getByRole('button', { name: 'Save and send a test email' }));
    await expect(page.getByText('Did it arrive?', { exact: false })).toBeVisible();
    await check(page);
    await press(page.getByRole('button', { name: 'Yes, use it for guests' }));
    await expect(page.getByText('In use')).toBeVisible();
    await check(page);
    await confirm(page.getByRole('button', { name: 'Stop' }), 'Stop');
    await expect(page.getByText("Guests' emails come from Tourkada's address again.")).toBeVisible();
    service.close();
});

test('a guide reports an incident, and a Manager deals with it', async ({ browser }) => {
    const guide = await browser.newContext({ storageState: session('field') });
    const phone = await guide.newPage();
    const words = `The railing of the boat broke (${suffix()}).`;
    await phone.goto(`${COMPANY}/portal`);
    await press(phone.getByRole('link', { name: 'Panglao Island Hopping' }).first());
    await press(phone.getByRole('link', { name: 'Report something' }));
    await tabTo(phone.getByRole('radio', { name: 'An incident' }));
    await phone.keyboard.press('Space');
    await type(phone.getByLabel('What happened'), words);
    await phone
        .getByLabel('Photo (optional)')
        .setInputFiles({ name: 'railing.png', mimeType: 'image/png', buffer: await phone.screenshot() });
    await check(phone);
    await press(phone.getByRole('button', { name: 'Send' }));
    await expect(phone.getByText('Sent. The office gets an email about it now.')).toBeVisible();
    await expect(phone.getByLabel('What happened')).toHaveValue('');
    await expect(phone.getByRole('img', { name: /^Photo with the report/ }).first()).toBeVisible();
    await check(phone);
    await guide.close();

    const office = await browser.newContext({ storageState: session('manager') });
    const page = await office.newPage();
    await page.goto(`${COMPANY}/portal`);
    await press(page.getByRole('link', { name: 'Read about an incident on Panglao Island Hopping' }));
    const report = page.getByRole('listitem').filter({ hasText: words });
    await press(report.getByRole('button', { name: 'Mark as dealt with' }));
    await expect(report.getByText(/^Dealt with by /)).toBeVisible();
    await check(page);
    await office.close();
});

/** How many pages the phone can show without a signal. */
const keptPages = (phone: Page) =>
    phone.evaluate(async () => {
        const names = await caches.keys();
        const pages = await Promise.all(names.map((name) => caches.match(name.replace('trip:', '/kept'))));

        return pages.filter(Boolean).length;
    });

test('a guide takes the rest of the money without a signal', async ({ browser }) => {
    const context = await browser.newContext();
    const phone = await context.newPage();
    const name = suffix() === 'desktop' ? 'Marco Dizon' : 'Lea Ramos';
    const booking = phone.getByRole('listitem').filter({ has: phone.getByRole('heading'), hasText: name });
    const arrived = booking.getByRole('button', { name: `Arrived: ${name}` });
    await phone.goto(`${COMPANY}/login`);
    await type(phone.getByLabel('Email'), 'field@example.com');
    await type(phone.getByLabel('Password'), 'password');
    await press(phone.getByRole('button', { name: 'Sign in' }));
    await press(phone.getByRole('link', { name: 'Panglao Island Hopping' }).first());
    await expect(booking.getByText('₱1,500.00 left to pay')).toBeVisible();
    await expect.poll(() => keptPages(phone)).toBe(2);

    await context.setOffline(true);
    await press(arrived);
    await expect(booking.getByRole('alert')).toHaveText(/₱1,500.00 is left to pay/);
    await expect(arrived).toHaveAttribute('aria-pressed', 'false');
    await press(booking.getByRole('button', { name: /^They pay in cash/ }));
    await check(phone);
    await press(booking.getByRole('button', { name: 'Save the money' }));
    await expect(booking.getByText('You took ₱1,500.00 in cash.')).toBeVisible();
    await expect(booking.getByText('left to pay')).toHaveCount(0);
    await press(arrived);
    await expect(arrived).toHaveAttribute('aria-pressed', 'true');
    await expect(phone.getByText('1 mark and 1 payment are on this phone.')).toBeVisible();

    await context.setOffline(false);
    await expect.poll(() => phone.evaluate(() => localStorage.getItem('tourkada.marks'))).toBe('[]');
    await expect(phone.getByRole('heading', { name: 'Cash taken on this trip' })).toBeVisible();
    await expect(arrived).toHaveAttribute('aria-pressed', 'true');
    await expect(booking.getByRole('alert')).toHaveCount(0);
    await check(phone);
    await context.close();
});

test('a guide checks guests in without a signal', async ({ browser }) => {
    const context = await browser.newContext();
    const phone = await context.newPage();
    const arrived = phone.getByRole('button', {
        name: suffix() === 'desktop' ? 'Arrived: Elena Cruz' : 'Arrived: Paolo Cruz',
    });
    await phone.goto(`${COMPANY}/login`);
    await type(phone.getByLabel('Email'), 'field@example.com');
    await type(phone.getByLabel('Password'), 'password');
    await press(phone.getByRole('button', { name: 'Sign in' }));
    await press(phone.getByRole('link', { name: 'Panglao Island Hopping' }).first());
    await expect(phone.getByText('This list also works without a signal.')).toBeVisible();
    await expect.poll(() => keptPages(phone)).toBe(2);

    await context.setOffline(true);
    await press(arrived);
    await expect(arrived).toHaveAttribute('aria-pressed', 'true');
    await expect(phone.getByText('1 mark is on this phone.')).toBeVisible();
    await check(phone);

    // The phone was off for a while...
    await phone.goto(`${COMPANY}/portal`);
    await press(phone.getByRole('link', { name: 'Panglao Island Hopping' }).first());
    await expect(arrived).toHaveAttribute('aria-pressed', 'true');

    await context.setOffline(false);
    await expect(phone.getByText('No signal.')).toHaveCount(0);
    await expect(phone.getByText('This list also works without a signal.')).toBeVisible();
    // Once it is sent, only the server knows it...
    await expect.poll(() => phone.evaluate(() => localStorage.getItem('tourkada.marks'))).toBe('[]');
    await phone.evaluate(() => localStorage.clear());

    // They sign out while the phone is still reading the pages to keep...
    await phone.addInitScript(() => {
        const read = window.fetch;
        const held: (() => void)[] = [];
        window.fetch = async (...request) => {
            const response = await read(...request);

            if (new Headers(request[1]?.headers).has('x-keep')) {
                await new Promise<void>((release) => held.push(release));
            }

            return response;
        };
        Object.assign(window, { held });
    });
    const held = () => phone.evaluate(() => (window as unknown as { held: (() => void)[] }).held.length);
    await phone.reload();
    await expect(arrived).toHaveAttribute('aria-pressed', 'true');
    await expect.poll(held).toBeGreaterThan(0);

    await press(phone.getByRole('button', { name: 'Sign out' }));
    await expect(phone).toHaveURL(`${COMPANY}/login`);
    await expect.poll(() => keptPages(phone)).toBe(0);
    await phone.evaluate(() => (window as unknown as { held: (() => void)[] }).held.forEach((release) => release()));
    // Long enough to keep a page again, if it still could...
    await phone.waitForTimeout(1_000);
    expect(await keptPages(phone)).toBe(0);
    await context.close();
});

test('signs in with a code', async ({ page }) => {
    await page.goto(`${COMPANY}/login`);
    await type(page.getByLabel('Email'), 'admin@example.com');
    await type(page.getByLabel('Password'), 'password');
    await press(page.getByRole('button', { name: 'Sign in' }));
    await expect(page).toHaveURL(`${COMPANY}/two-step`);
    await check(page);

    // Each code works once, and the other screen size may have just used this one...
    await expect(async () => {
        await page.getByLabel('Code').fill(code(readFileSync('test-results/admin.key', 'utf8'), 1));
        await page.keyboard.press('Enter');
        await expect(page).toHaveURL(`${COMPANY}/portal`, { timeout: 2_000 });
    }).toPass({ intervals: [5_000], timeout: 50_000 });
});

test('a tour company asks for a demonstration', async ({ page, browser }) => {
    const company = `Siargao Surf Trips ${suffix()}`;
    await page.goto(COMPANY.replace('red-carabao.', ''));
    await check(page);

    // Three places sell one boat of 12 seats...
    await press(page.getByRole('button', { name: 'An agent: Book 3 seats' }));
    await expect(page.getByText('6 seats left, everywhere.')).toBeVisible();
    await press(page.getByRole('button', { name: 'An agent: Book 3 seats' }));
    await press(page.getByRole('button', { name: 'Your website: Book 2 seats' }));
    await expect(page.getByRole('button', { name: /Only 1 left$/ })).toHaveCount(2);
    await press(page.getByRole('button', { name: 'Your office: Book 1 seat' }));
    await expect(page.getByText('Full, everywhere at once.')).toBeVisible();
    await check(page);
    await page.getByText('Pink', { exact: true }).click();
    await check(page);

    await type(page.getByLabel('Your name'), 'Kai Reyes');
    await type(page.getByLabel('Your company'), company);
    await type(page.getByLabel('Email address'), `kai-${suffix()}@example.com`);
    await type(page.getByLabel('Phone number (optional)'), '12');
    const send = page.locator('form').getByRole('button', { name: 'Ask for a demonstration' });
    await press(send);
    await expect(page.getByText(/^Enter a phone number with its country code/)).toBeVisible();
    await check(page);
    await type(page.getByLabel('Phone number (optional)'), '+63 917 555 0177');
    await press(send);
    await expect(page.getByText('Thank you. We have your request, and we write to you by email.')).toBeVisible();
    await check(page);

    const team = await browser.newContext({ storageState: session('owner') });
    const inbox = await team.newPage();
    await inbox.goto(`${TEAM}/demonstrations`);
    const request = inbox.getByRole('listitem').filter({ hasText: company });
    await expect(request.getByRole('link', { name: '+63 917 555 0177' })).toBeVisible();
    await check(inbox);
    await press(request.getByRole('button', { name: 'Delete' }));
    await press(inbox.getByRole('alertdialog').getByRole('button', { name: 'Delete' }));
    await expect(inbox.getByText('The request is deleted.')).toBeVisible();
    await expect(request).toHaveCount(0);
    await team.close();
});

test('the Tourkada team tells every company something', async ({ browser }) => {
    const team = await browser.newContext({ storageState: session('owner') });
    const page = await team.newPage();
    const text = `Tourkada is closed for repairs on Sunday, from 1 to 2 AM (${suffix()}).`;
    await page.goto(`${TEAM}/notices`);
    await type(page.getByLabel('Notice'), text);
    await page.getByLabel('Show until').fill('2099-01-31T09:00');
    await press(page.getByRole('button', { name: 'Show to everyone' }));
    await expect(page.getByRole('listitem').filter({ hasText: text })).toBeVisible();
    await check(page);

    const office = await browser.newContext({ storageState: session('manager') });
    const portal = await office.newPage();
    await portal.goto(`${COMPANY}/bookings`);
    await expect(portal.getByRole('region', { name: 'Notice from Tourkada' }).filter({ hasText: text })).toBeVisible();
    await check(portal);

    // The other tests start without it...
    const row = page.getByRole('listitem').filter({ hasText: text });
    await press(row.getByRole('button', { name: 'Remove' }));
    await press(page.getByRole('alertdialog').getByRole('button', { name: 'Remove' }));
    await expect(page.getByText('The notice is gone.')).toBeVisible();
    await expect(row).toHaveCount(0);
    await portal.reload();
    await expect(portal.getByText(text)).toHaveCount(0);
    await team.close();
    await office.close();
});

test('the menu opens with one button on a phone', async ({ browser }, { project }) => {
    const page = await (await browser.newContext({ storageState: session('admin') })).newPage();
    await page.goto(`${COMPANY}/portal`);
    const button = page.getByRole('button', { name: /^Menu/ });
    const packages = page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Packages' });

    if (project.name === 'desktop') {
        await expect(button).toBeHidden();
        await expect(packages).toBeVisible();

        return;
    }

    await expect(packages).toBeHidden();
    await press(button);
    await expect(packages).toBeVisible();
    await check(page);
    await page.keyboard.press('Escape');
    await expect(packages).toBeHidden();
    await press(button);
    await press(packages);
    await expect(page.getByRole('heading', { name: 'Packages', level: 1 })).toBeVisible();
    await expect(packages).toBeHidden();
});

test('an Admin sees the first page before saving it', async ({ page, browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const office = await context.newPage();
    await office.goto(`${COMPANY}/settings`);
    const picture = await office.screenshot();
    await press(office.getByRole('link', { name: /^First page/ }));
    await expect(office.getByText('When do you want to go?')).toBeVisible();

    const headline = `Slow days on the islands of Bohol ${suffix()}`;
    await type(office.getByLabel('Headline', { exact: true }), headline);
    await office.locator('#photo').setInputFiles({ name: 'boat.png', mimeType: 'image/png', buffer: picture });
    await type(office.getByLabel('What it shows'), 'A boat at noon');
    await expect(office.getByText(headline)).toBeVisible();
    await expect(office.locator('img[src^="blob:"]')).toBeVisible();
    await check(office);

    // Visitors still see the saved one...
    await page.goto(COMPANY);
    await expect(page.getByRole('heading', { level: 1, name: 'When do you want to go?' })).toBeVisible();

    await press(office.getByRole('button', { name: 'Save first page' }));
    await expect(office.getByText('First page saved.')).toBeVisible();
    await expect(office.locator('img[src^="blob:"]')).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole('heading', { level: 1, name: headline })).toBeVisible();
    await expect(page.getByRole('img', { name: 'A boat at noon' })).toBeVisible();
    await check(page);

    await office.getByLabel('Headline', { exact: true }).fill('');
    await press(office.getByRole('button', { name: "Use the next trip's photo" }));
    const saved = office.waitForResponse((response) => response.request().method() === 'POST');
    await press(office.getByRole('button', { name: 'Save first page' }));
    await saved;
    await expect(office.getByText('When do you want to go?')).toBeVisible();
    await expect(office.getByLabel('What it shows')).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole('heading', { level: 1, name: 'When do you want to go?' })).toBeVisible();
    await expect(page.getByRole('img', { name: 'A boat at noon' })).toHaveCount(0);
    await context.close();
});

test('an Admin chooses the look of the site', async ({ page, browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const office = await context.newPage();
    await office.goto(`${COMPANY}/settings`);
    await press(office.getByRole('link', { name: /^Look/ }));
    const color = office.getByLabel('Your own color', { exact: true });
    const before = await color.inputValue();

    for (const { name, colors } of themes) {
        await office.getByRole('radio', { name: new RegExp(`^${name}`) }).focus();
        await office.keyboard.press('Space');
        await expect(office.getByRole('heading', { name: `Your site in ${name}` })).toBeVisible();

        for (const [title, value] of colors) {
            await press(office.getByRole('button', { name: title }));
            await expect(color).toHaveValue(value);
        }

        await check(office);
    }

    // Visitors see the new look once it is saved...
    await page.goto(COMPANY);
    await expect(page.locator('.site')).toHaveAttribute('data-theme', 'island');
    await press(office.getByRole('button', { name: 'Save look' }));
    await expect(office.getByText('Your site has its new look.')).toBeVisible();
    await page.reload();
    await expect(page.locator('.site')).toHaveAttribute('data-theme', 'heritage');

    await color.fill('#ffee99');
    await press(office.getByRole('button', { name: 'Save look' }));
    await expect(
        office.getByText('This color is too light to read with white text. Choose a darker one.'),
    ).toBeVisible();
    await office.getByRole('radio', { name: /^Island/ }).check();
    await color.fill(before);
    await press(office.getByRole('button', { name: 'Save look' }));
    await expect(office.getByText('This color is too light')).toHaveCount(0);
    await page.reload();
    await expect(page.locator('.site')).toHaveAttribute('data-theme', 'island');
    await context.close();
});

test('an Admin writes about a place', async ({ page, browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const office = await context.newPage();
    const words = `White sand and slow mornings ${suffix()}`;
    await office.goto(`${COMPANY}/settings`);
    await press(office.getByRole('link', { name: /^Where you run trips/ }));
    await press(office.getByRole('link', { name: /the text about Panglao$/ }));
    await type(office.getByLabel('Text', { exact: true }), `**${words}**`);
    await press(office.getByRole('button', { name: 'See how the text looks' }));
    await expect(office.locator('strong', { hasText: words })).toBeVisible();
    await check(office);
    await press(office.getByRole('button', { name: 'Save text' }));
    await expect(office.getByText('Text about Panglao saved.')).toBeVisible();

    await page.goto(`${COMPANY}/places/panglao`);
    await expect(page.locator('strong', { hasText: words })).toBeVisible();
    await check(page);
    await context.close();
});

test('an Admin says where they run trips, and the site gets the menu that fits', async ({ page, browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const office = await context.newPage();
    const places = `${COMPANY}/settings/site/places`;
    const menu = async () => {
        await page.goto(COMPANY);

        if (page.viewportSize()!.width < 1024) {
            await press(page.getByRole('button', { name: 'Menu' }));
        }

        return page.getByRole('banner').getByRole('link', { name: 'Destinations' }).filter({ visible: true });
    };
    const choose = async (name: string) => {
        await office.goto(places);
        await office.getByRole('radio', { name }).check();
        await press(office.getByRole('button', { name: 'Save', exact: true }));
        await expect(office.getByText('Your site follows it from now on.')).toBeVisible();
    };

    await choose('One area');
    await expect(await menu()).toHaveCount(0);

    await choose('One country');
    await (await menu()).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Where do you want to go?' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Panglao', exact: true })).toBeVisible();
    await check(page);

    await choose('Several countries');
    await check(office);
    // A copy, because a trip abroad loses the stops that other tests look for...
    const trip = `Ha Long Bay ${suffix()}`;
    await office.goto(`${COMPANY}/packages`);
    await press(office.getByRole('link', { name: 'Siquijor Long Weekend' }).first());
    await confirm(office.getByRole('button', { name: 'Copy', exact: true }), 'Copy');
    await expect(office.getByText('This is a copy of')).toBeVisible();
    await office.locator('#title').fill(trip);
    await office.locator('#place').fill('Ha Long');
    await office.getByLabel('Country').selectOption({ label: 'Vietnam' });
    await expect(office.getByText('Ho Chi Minh time.').first()).toBeVisible();
    // The stops of the copy are in the Philippines...
    for (const day of await office.locator('summary', { hasText: /^Day \d/ }).all()) {
        await day.click();
    }
    const remove = office.getByRole('button', { name: /^Remove stop / }).first();
    while ((await remove.count()) > 0) {
        await remove.click();
    }
    const stop = office.getByRole('combobox', { name: 'Add a stop to day 1 (optional)' });
    await type(stop, 'hanoi');
    await office.keyboard.press('Enter');
    await expect(office.getByLabel('Name of stop 1')).toHaveValue('Hanoi');
    await type(stop, 'ha long quang');
    await office.keyboard.press('Enter');
    await expect(office.getByRole('img', { name: 'Map of the route: Hanoi, then Ha Long' })).toBeVisible();
    await check(office);
    await press(office.getByRole('button', { name: 'Save changes' }));
    await expect(office.getByText('Changes saved.')).toBeVisible();
    await confirm(office.getByRole('button', { name: 'Publish', exact: true }), 'Publish');
    await expect(office.getByRole('button', { name: 'Unpublish' })).toBeVisible();

    await (await menu()).click();
    await press(page.getByRole('link', { name: 'Vietnam' }));
    await expect(page.getByRole('heading', { level: 1, name: 'Vietnam' })).toBeVisible();
    await expect(page.getByRole('link', { name: trip })).toBeVisible();
    await check(page);
    await page.getByRole('link', { name: trip }).click();
    await expect(page.getByText('All times are Ho Chi Minh time')).toBeVisible();
    await expect(page.getByRole('img', { name: 'Map of the route: Hanoi, then Ha Long' })).toBeVisible();
    await check(page);
    await page.goBack();
    await page.getByRole('link', { name: 'Philippines' }).click();
    await expect(page.getByRole('region', { name: 'Places in the Philippines' })).toContainText('Panglao');
    await page.getByRole('link', { name: 'Choose by date and guests' }).click();
    await expect(page.getByRole('combobox', { name: 'Country' })).toHaveValue('PH');
    await page.getByRole('combobox', { name: 'Country' }).selectOption('');
    await expect(page).not.toHaveURL(/country=/);

    await confirm(office.getByRole('button', { name: 'Archive' }), 'Archive');
    await expect(office.getByRole('button', { name: 'Restore' })).toBeVisible();
    await choose('One country');
    await context.close();
});

test('a video of a trip plays only when a guest presses it', async ({ page, browser }) => {
    const context = await browser.newContext({ storageState: session('manager') });
    const office = await context.newPage();
    const trip = `Filmed ${suffix()}`;
    await office.goto(`${COMPANY}/packages`);
    await press(office.getByRole('link', { name: 'Siquijor Long Weekend' }).first());
    await confirm(office.getByRole('button', { name: 'Copy', exact: true }), 'Copy');
    await expect(office.getByText('This is a copy of')).toBeVisible();
    await office.locator('#title').fill(trip);
    await press(office.locator('summary', { hasText: 'Videos' }));
    await office.getByRole('button', { name: 'Add a video' }).click();
    await office.getByLabel('Link of the video').fill('https://example.com/video');
    await office.getByLabel('Title of the video').fill('The falls in the morning');
    await press(office.getByRole('button', { name: 'Save changes' }));
    await expect(office.getByText('Copy the link of one video on YouTube or Vimeo.')).toBeVisible();
    await check(office);
    await office.getByLabel('Link of the video').fill('https://youtu.be/aBcDe-_1234');
    await press(office.getByRole('button', { name: 'Save changes' }));
    await expect(office.getByText('Changes saved.')).toBeVisible();
    await confirm(office.getByRole('button', { name: 'Publish', exact: true }), 'Publish');
    await expect(office.getByRole('button', { name: 'Unpublish' })).toBeVisible();

    const elsewhere: string[] = [];
    page.on('request', (request) => {
        if (!request.url().startsWith(COMPANY) && request.url().startsWith('http')) {
            elsewhere.push(request.url());
        }
    });
    await page.route('https://www.youtube-nocookie.com/**', (route) =>
        route.fulfill({ contentType: 'text/html', body: '<title>Player</title><p>The video plays</p>' }),
    );
    await page.goto(`${COMPANY}/tours/${await office.getByLabel('Web address').inputValue()}`);
    await expect(page.getByRole('heading', { level: 1, name: trip })).toBeVisible();
    const play = page.getByRole('button', { name: 'Play the video: The falls in the morning' });
    await play.scrollIntoViewIfNeeded();
    await check(page);
    expect(elsewhere).toEqual([]);

    await play.click();
    await expect(
        page.frameLocator('iframe[title="The falls in the morning"]').getByText('The video plays'),
    ).toBeVisible();
    expect(elsewhere).toEqual(['https://www.youtube-nocookie.com/embed/aBcDe-_1234?autoplay=1&rel=0']);
    await context.close();
});

test('a guest also sees prices in their own currency', async ({ page }) => {
    let asked = 0;
    await page.route('**/exchange-rates', (route) => {
        asked += 1;

        return route.fulfill({ json: { day: '2026-12-23', per_peso: { JPY: 2.5, USD: 0.0156 } } });
    });
    await page.goto(`${COMPANY}/tours/siquijor-long-weekend`);
    const card = page.getByRole('complementary', { name: 'Book this trip' });
    await expect(card.getByText('This is the full price.')).toBeVisible();
    // Nobody needs the rates before a guest asks...
    expect(asked).toBe(0);
    await card.getByLabel('Also show prices in').selectOption({ label: 'US dollars' });
    await expect(card.getByText(/^about USD\s139$/)).toHaveCount(2);
    await expect(card.getByText('You pay in pesos, and only the price in pesos counts.')).toBeVisible();
    await check(page);

    // The choice stays, also on the page where they book...
    await press(card.getByRole('link', { name: /^Book / }));
    await expect(page.getByRole('button', { name: 'Send booking' })).toBeVisible();
    await expect(page.getByText(/^about USD\s139$/)).toBeVisible();
    await expect(page.getByText('only the price in pesos counts')).toBeVisible();
    await check(page);
    await page.getByLabel('Also show prices in').selectOption({ label: 'Swiss francs' });
    await expect(page.getByText('We have no rate for this currency today.')).toBeVisible();
    await page.getByLabel('Also show prices in').selectOption({ label: 'Pesos only' });
    await expect(page.getByText(/^about /)).toHaveCount(0);
});

test('a button on another website opens the booking site', async ({ browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const page = await context.newPage();
    await page.goto(`${COMPANY}/settings`);
    await press(page.getByRole('link', { name: /^Booking button/ }));
    await type(page.getByLabel('Words on it'), 'Reserve <now>');
    const code = await page.getByLabel('Paste this into your website').inputValue();
    await check(page);

    await page.goto('about:blank');
    await page.setContent(`<!DOCTYPE html><html lang="en"><title>Our website</title><p>Welcome</p>${code}</html>`);
    await page.getByRole('link', { name: 'Reserve <now>' }).click();
    await expect(page).toHaveURL(`${COMPANY}/`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await context.close();
});

test('an Admin brings a spreadsheet along', async ({ browser }) => {
    const context = await browser.newContext({ storageState: session('admin') });
    const page = await context.newPage();
    const title = `Camiguin by ${suffix()}`;
    const file = (text: string) => ({ name: 'packages.csv', mimeType: 'text/csv', buffer: Buffer.from(text) });
    await page.goto(`${COMPANY}/settings`);
    await press(page.getByRole('link', { name: /^Bring your data along/ }));

    // Where most people start...
    const example = page.waitForEvent('download');
    await page.getByRole('link', { name: 'Get an example file' }).first().click();
    expect(readFileSync(await (await example).path(), 'utf8')).toContain('"Title","Price","Summary"');

    await page.getByLabel('File with packages').setInputFiles(file(`Title,Price\n${title},cheap\n`));
    await press(page.getByRole('button', { name: 'Read in packages' }));
    await expect(page.getByText('Nothing was saved. Fix 1 line and send the file again.')).toBeVisible();
    await expect(page.getByText(/^Price "cheap" isn't clear/)).toBeVisible();
    await check(page);

    await page.getByLabel('File with packages').setInputFiles(file(`Title,Price\n${title},"3,500"\n`));
    await press(page.getByRole('button', { name: 'Read in packages' }));
    await expect(page.getByText('Saved 1 draft package.')).toBeVisible();
    await page.goto(`${COMPANY}/packages`);
    await expect(page.getByRole('link', { name: title })).toBeVisible();
    await context.close();
});

test.describe('a Manager', () => {
    test.use({ storageState: session('manager') });

    test('publishes a package', async ({ page }) => {
        const title = `Siquijor by ${suffix()}`;
        await page.goto(`${COMPANY}/packages`);
        await press(page.getByRole('link', { name: 'New package' }));
        await type(page.getByLabel('Title', { exact: true }).first(), title);
        await type(page.getByLabel('Summary'), 'Waterfalls, old churches and a quiet beach.');
        await press(page.locator('summary', { hasText: 'Highlights' }));
        await type(page.getByLabel('Highlights (optional)'), 'A swim under the falls\nThe oldest tree of the island');
        await press(page.locator('summary', { hasText: 'Who it suits' }));
        await choose(page.getByLabel('Activity level (optional)'), '3. Moderate');
        await expect(page.getByText('Guests read: A few hours of walking or swimming a day')).toBeVisible();
        await type(page.getByLabel('Good for (optional)'), 'Swimmers\nFamilies');
        await type(page.getByLabel('Not for (optional)'), 'Children under 7');
        await press(page.getByRole('button', { name: 'Add a day' }));
        await type(page.getByLabel('Title', { exact: true }).nth(1), 'Around the island');
        await type(page.getByLabel('What happens'), 'We leave the port at 8 and are back before dark.');

        // By its name, and by a position from Google Maps for what isn't in the list...
        const stop = page.getByRole('combobox', { name: 'Add a stop to day 1 (optional)' });
        await type(stop, 'larena siq');
        await expect(page.getByRole('option', { name: 'Larena, Siquijor' })).toBeVisible();
        await check(page);
        await page.keyboard.press('Enter');
        await expect(page.getByLabel('Name of stop 1')).toHaveValue('Larena');
        await stop.fill('Nowhere at all');
        await expect(page.getByText("We don't know that place.")).toBeVisible();
        await stop.fill('35.68123, 139.69123');
        await expect(page.getByText('This position is outside the Philippines.')).toBeVisible();
        await stop.fill('lazi');
        await stop.blur();
        await expect(page.getByText('This stop is not added yet.')).toBeVisible();
        await stop.fill(
            'https://www.google.com/maps/place/Cambugahay+Falls/@9.13,123.62,15z/data=!3m1!4b1!3d9.1353!4d123.6277',
        );
        await expect(page.getByLabel('Name of stop 2')).toHaveValue('Cambugahay Falls');
        await stop.fill('9.2745, 123.6416');
        await expect(page.getByLabel('Name of stop 3')).toBeFocused();
        await page.keyboard.type('Tulapos');
        await press(page.getByRole('button', { name: 'Move stop 3 up' }));
        await expect(page.getByLabel('Name of stop 2')).toHaveValue('Tulapos');
        await expect(
            page.getByRole('img', { name: 'Map of the route: Larena, then Tulapos, then Cambugahay Falls' }),
        ).toBeVisible();
        await tabTo(page.getByRole('checkbox', { name: 'Lunch' }));
        await page.keyboard.press('Space');
        await type(page.getByLabel('Included', { exact: true }), 'Van\nLunch');
        await type(page.getByLabel('Meeting point'), 'Siquijor Port');
        await tabTo(page.getByLabel('Departure time'));
        await page.keyboard.type('0800AM');
        await type(page.getByLabel('Price per person'), '1800');
        await type(page.getByLabel('Maximum guests'), '12');
        await press(page.getByRole('button', { name: 'Save as draft' }));

        await expect(page.getByRole('heading', { name: title })).toBeVisible();

        await page
            .getByLabel('Add a photo')
            .setInputFiles({ name: 'falls.png', mimeType: 'image/png', buffer: PICTURE });
        await type(page.getByLabel('What it shows'), 'Cambugahay Falls');
        await press(page.getByRole('button', { name: 'Add photo' }));
        await expect(page.getByRole('img', { name: 'Cambugahay Falls' })).toBeVisible();
        await check(page);

        await confirm(page.getByRole('button', { name: 'Publish' }), 'Publish');
        await expect(page.getByText('Published', { exact: true })).toBeVisible();
        await page.reload();
        await press(page.locator('summary', { hasText: 'Day 1' }));
        await expect(page.getByLabel('Name of stop 3')).toHaveValue('Cambugahay Falls');
        await expect(page.getByRole('checkbox', { name: 'Lunch' })).toBeChecked();
    });

    test('is asked before unsaved changes are lost', async ({ page }) => {
        const unsaved = page.getByText('You have changes that aren’t saved.');
        const questions: string[] = [];
        let leaves = false;
        page.on('dialog', async (dialog) => {
            questions.push(dialog.message());
            await (leaves ? dialog.accept() : dialog.dismiss());
        });
        await page.goto(`${COMPANY}/packages`);
        await press(page.getByRole('link', { name: 'Siquijor Long Weekend' }).first());
        // A copy, because a trip with bookings also asks what to tell its guests...
        await confirm(page.getByRole('button', { name: 'Copy', exact: true }), 'Copy');
        await expect(page.getByText('This is a copy of')).toBeVisible();
        const address = page.url();
        const back = page.getByRole('link', { name: 'Back to packages' });
        await expect(unsaved).toHaveCount(0);
        await type(page.getByLabel('Meeting point'), 'Siquijor Port, gate 2');
        await expect(unsaved).toBeVisible();
        await press(back);
        await expect.poll(() => questions).toEqual(['Leave without saving your changes?']);
        await expect(page.getByLabel('Meeting point')).toHaveValue('Siquijor Port, gate 2');
        expect(page.url()).toBe(address);

        // Something wrong in a folded part opens it...
        await page.getByLabel('Meeting point').fill('Siquijor Port');
        await press(page.locator('summary', { hasText: 'Videos' }));
        await press(page.getByRole('button', { name: 'Add a video' }));
        await type(page.getByLabel('Title of the video'), 'The falls');
        await press(page.locator('summary', { hasText: 'Videos' }));
        await expect(page.getByLabel('Link of the video')).toBeHidden();
        await press(page.getByRole('button', { name: 'Save changes' }));
        await expect(page.getByLabel('Link of the video')).toBeVisible();
        await press(page.getByRole('button', { name: 'Remove video 1' }));

        await press(page.getByRole('button', { name: 'Save changes' }));
        await expect(page.getByText('Changes saved.')).toBeVisible();
        await expect(unsaved).toHaveCount(0);
        await type(page.getByLabel('Summary'), 'Typed by mistake.');
        leaves = true;
        await press(back);
        await expect(page.getByRole('heading', { level: 1, name: 'Packages' })).toBeVisible();
        expect(questions).toHaveLength(2);
    });

    test('writes a post, and nothing harmful in it runs', async ({ page, browser }) => {
        const title = `Rainy days by ${suffix()}`;
        await page.goto(`${COMPANY}/posts`);
        await press(page.getByRole('link', { name: 'New post' }));
        await type(page.getByLabel('Title'), title);
        await type(page.getByLabel('Summary'), 'What we do when it pours.');
        await type(
            page.getByLabel('Text', { exact: true }),
            [
                '# Stay dry',
                '<script>window.harmed = 1</script>',
                '<img src=x onerror="window.harmed = 2">',
                '![a picture](https://tracker.example/pixel.png)',
                '[free trip](javascript:window.harmed=3)',
                '[our trips](/)',
            ].join('\n\n'),
        );
        await press(page.getByRole('button', { name: 'See how the text looks' }));
        await expect(page.getByRole('heading', { level: 2, name: 'Stay dry' })).toBeVisible();
        await check(page);
        await press(page.getByRole('button', { name: 'Save draft' }));
        await expect(page.getByText('Draft', { exact: true })).toBeVisible();

        await confirm(page.getByRole('button', { name: 'Publish now' }), 'Publish now');
        await expect(page.getByRole('link', { name: 'See it on the site' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Publish now' })).toHaveCount(0);
        await check(page);

        const visitor = await browser.newPage();
        const visited: string[] = [];
        visitor.on('request', (request) => visited.push(request.url()));
        await visitor.goto(`${COMPANY}/blog`);
        await visitor.getByRole('link', { name: title }).click();
        const text = visitor.locator('.post-text');
        await expect(text.getByRole('heading', { level: 2, name: 'Stay dry' })).toBeVisible();
        await expect(text.locator('script, img')).toHaveCount(0);
        await expect(text.getByText('window.harmed = 1')).toBeVisible();
        await text.getByText('free trip').click();
        expect(await visitor.evaluate(() => (window as { harmed?: number }).harmed)).toBeUndefined();
        expect(visited.filter((url) => url.includes('tracker.example'))).toEqual([]);
        await text.getByRole('link', { name: 'our trips' }).click();
        await expect(visitor.getByRole('heading', { level: 1, name: 'When do you want to go?' })).toBeVisible();
        await visitor.close();
    });

    test('moves guests, and one of them accepts by link', async ({ page }) => {
        // Today's trip comes first. Everyone on the one after next goes to the one after the draft, and the next screen size moves them on...
        const row = suffix() === 'desktop' ? 2 : 3;
        await page.goto(`${COMPANY}/departures`);
        await press(page.locator('main table a').nth(row));
        await press(page.getByRole('link', { name: 'Move guests' }));
        await check(page);
        await press(page.getByLabel('New date'));
        await expect(async () => {
            await page.keyboard.press('End');
            await expect(page.getByRole('option').last()).toBeFocused({ timeout: 200 });
        }).toPass();
        await page.keyboard.press('Enter');
        await type(page.getByLabel('Reason'), 'Rough seas');
        await press(page.getByRole('button', { name: 'Ask the guests' }));
        await expect(page.getByRole('heading', { name: /^Waiting for \d+ answers?$/ })).toBeVisible();
        await check(page);
        const answers = page.url();

        await page.goto(emailedLink('/date-changes/'));
        await check(page);
        await tabTo(page.getByRole('radio').first());
        await page.keyboard.press('Space');
        await press(page.getByRole('button', { name: 'Send my answer' }));
        await expect(page.getByRole('heading', { name: /^Your trip is on / })).toBeVisible();
        await check(page);

        await page.goto(answers);
        await expect(page.getByText('Accepted', { exact: true })).toBeVisible();

        // The others say yes by phone...
        for (let left = await page.getByRole('button', { name: /^Record/ }).count(); left > 0; left--) {
            await press(page.getByRole('button', { name: /^Record/ }).first());
            await tabTo(page.getByRole('radio').first());
            await page.keyboard.press('Space');
            await press(page.getByRole('button', { name: 'Save answer' }));
            await expect(page.getByRole('button', { name: /^Record/ })).toHaveCount(left - 1);
        }

        await expect(page.getByRole('heading', { name: 'Everyone has answered' })).toBeVisible();
    });

    test('gives a date a group chat', async ({ page }) => {
        await page.goto(`${COMPANY}/departures`);
        await page.locator('a[href*="/edit"]').first().click();
        const link = page.getByLabel('Link to join');
        await press(page.getByRole('button', { name: /^(Add|Change) group chat$/ }));
        await link.fill('http://chat.example.com/panglao');
        await page.getByRole('button', { name: 'Save link' }).click();
        await expect(link).toHaveAttribute('aria-invalid', 'true');
        await check(page);
        await link.fill('https://chat.example.com/panglao');
        await page.getByRole('button', { name: 'Save link' }).click();
        await expect(page.getByText('Link saved.')).toBeVisible();
        await page.reload();
        await expect(page.getByText('https://chat.example.com/panglao')).toBeVisible();
    });

    test('chooses a boat, and hears that it is too small', async ({ page }) => {
        const boat = `MB Amihan ${suffix()}`;
        await page.goto(`${COMPANY}/departures`);
        await press(page.getByRole('link', { name: 'Vans and boats' }));
        await type(page.getByLabel('Name'), boat);
        await choose(page.getByLabel('Kind'), 'Boat');
        await type(page.getByLabel('Seats for guests'), '1');
        await press(page.getByRole('button', { name: 'Add', exact: true }));
        await expect(page.getByText(boat, { exact: true })).toBeVisible();
        await check(page);

        // The trip of next week has more guests than the boats of both screen sizes have seats...
        await page.goto(`${COMPANY}/portal`);
        await press(page.getByRole('link', { name: /^Bohol Countryside Day Tour/ }).first());
        await press(page.getByRole('button', { name: /^(Choose|Change) vans and boats$/ }));
        await tabTo(page.getByRole('checkbox', { name: boat }));
        await page.keyboard.press('Space');
        await press(page.getByRole('button', { name: 'Save vans and boats' }));
        await expect(page.getByText('Vans and boats saved.')).toBeVisible();
        await expect(page.getByText(/^The boats have \d+ seats? for \d+ guests\.$/)).toBeVisible();
        await check(page);
    });

    test('writes down what a trip costs and sees the profit', async ({ page }) => {
        await page.goto(`${COMPANY}/departures`);
        await press(page.getByRole('link', { name: 'Siquijor Long Weekend' }).first());
        await press(page.getByRole('link', { name: 'Costs' }));
        await expect(page.getByRole('heading', { name: 'Costs and profit' })).toBeVisible();

        // The other screen size may have been here first...
        for (let left = await page.getByRole('button', { name: /^Remove / }).count(); left > 0; left--) {
            await press(page.getByRole('button', { name: /^Remove / }).first());
        }

        await press(page.getByRole('button', { name: 'Add a cost' }));
        await type(page.getByLabel('What it is'), 'Van');
        await type(page.getByLabel('Amount'), suffix() === 'desktop' ? '4500' : '5200.50');
        await press(page.getByRole('button', { name: 'Save costs' }));
        await expect(page.getByText('Costs saved.')).toBeVisible();
        await expect(page.getByText(suffix() === 'desktop' ? '₱4,500.00' : '₱5,200.50')).toBeVisible();
        await check(page);
    });

    test('writes news and tries it out', async ({ page }) => {
        const subject = `New boats, ${suffix()}`;
        await page.goto(`${COMPANY}/newsletters`);
        await check(page);
        await press(page.getByRole('link', { name: 'Write news' }));
        await type(page.getByLabel('Subject'), subject);
        await type(page.getByLabel('Text'), 'Our new boats are here.\n\nCome and see them.');
        await page.getByLabel('Bohol Countryside Day Tour').click();
        await check(page);
        await press(page.getByRole('button', { name: 'Save draft' }));
        await expect(page.getByRole('heading', { level: 1, name: subject })).toBeVisible();
        await check(page);

        await press(
            page.getByRole('link', { name: 'Send me a test' }).or(page.getByRole('button', { name: 'Send me a test' })),
        );
        await expect(page.getByText(/^Sent to /)).toBeVisible();

        await press(page.getByRole('button', { name: 'Send', exact: true }));
        await press(page.getByRole('alertdialog').getByRole('button', { name: 'Send' }));
        await expect(page.getByText(/^On its way to \d+ (person|people)\.$/)).toBeVisible();
        await expect(page.getByText(/^Sent by .* to \d+ (person|people)/)).toBeVisible();
        await check(page);
    });

    test('gives everyone a room', async ({ page }) => {
        const room = `Twin ${suffix()}`;
        await page.goto(`${COMPANY}/departures`);
        await press(page.getByRole('link', { name: 'Siquijor Long Weekend' }).first());
        await press(page.getByRole('link', { name: 'Rooms' }));
        await type(page.getByLabel('Name'), room);
        await press(page.getByRole('button', { name: 'Add', exact: true }));
        await expect(page.getByText('Room added.')).toBeVisible();

        for (const guest of ['Sofia Marin', 'Pablo Marin']) {
            await page.getByLabel(guest).selectOption(room);
        }

        await expect(page.getByText(`${room} 2 of 2`)).toBeVisible();
        await press(page.getByRole('button', { name: 'Save rooms' }));
        await expect(page.getByText('Rooms saved.')).toBeVisible();
        await expect(page.getByText('Every guest has a room.')).toBeVisible();
        await check(page);
    });

    test('takes a booking', async ({ page }) => {
        await page.goto(`${COMPANY}/bookings`);
        await press(page.getByRole('link', { name: 'New booking' }));
        await press(page.getByRole('link', { name: /Bohol Countryside Day Tour/ }).first());
        await type(page.getByLabel('Last name'), `Reyes ${suffix()}`);
        await type(page.getByLabel('Email', { exact: true }), 'reyes@example.com');
        await type(page.getByLabel('Contact number'), '+63 917 555 0133');
        await choose(page.getByLabel('Where it came from'), 'Phone call');
        await press(page.getByRole('button', { name: 'Hold seats' }));

        await expect(page.getByRole('heading', { name: /^Booking [A-Z0-9]{8}$/ })).toBeVisible();
        await expect(page.getByText(`Reyes ${suffix()}`).first()).toBeVisible();
        await check(page);

        await confirm(page.getByRole('button', { name: 'Confirm booking' }), 'Confirm booking');
        await confirm(page.getByRole('button', { name: 'Send confirmation' }), 'Send confirmation');
        await expect(page.getByText(/^Your booking [A-Z0-9]{8} is confirmed$/).first()).toBeVisible();
        await check(page);
    });
});
