import { createHmac } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import axe from 'axe-core';
import { expect, type Locator, type Page, test as base } from '@playwright/test';

const port = new URL(process.env.BROWSER_URL ?? 'http://localhost').port;

/** The address of a company, or of the team's own site. */
export const site = (label: string) => `http://${label}.localhost:${port}`;
export const COMPANY = site('red-carabao');
export const TEAM = site('admin');

export const CHECKED = 'test-results/checked';

/** Where sign-in.setup.ts keeps each person's session. */
export const session = (person: string) => `test-results/${person}.json`;

/** A page that fails its test when the browser reports an error. */
export const test = base.extend<{ page: Page }>({
    page: async ({ page }, use) => {
        const problems: string[] = [];
        page.on('pageerror', (error) => problems.push(error.message));
        page.on('console', (message) => {
            // The browser reports a page we expect to be missing or paused...
            const isExpected = /status of (403|404)/.test(message.text());
            // This answer is how Inertia sends someone to another website, such as a payment provider...
            const isLeaving =
                message.text().includes('status of 409') &&
                /\/(my-(?:payment|gift-voucher)\/\d+\/online|practice-payment\/[\w-]+)$/.test(
                    new URL(message.location().url).pathname,
                );

            if (message.type() === 'error' && !isExpected && !isLeaving) {
                problems.push(message.text());
            }
        });
        await use(page);
        expect(problems).toEqual([]);
    },
});

export { expect };

/** Move with the Tab key until the element has the focus, as someone without a mouse does. */
export async function tabTo(target: Locator) {
    const page = target.page();
    await expect(target).toBeVisible();

    for (let presses = 0; presses < 120; presses++) {
        if (await target.evaluate((element) => element === document.activeElement)) {
            return;
        }

        await page.keyboard.press('Tab');
    }

    throw new Error(`The Tab key never reaches ${target.toString()}`);
}

export async function type(field: Locator, text: string) {
    await tabTo(field);
    await field.page().keyboard.insertText(text);
}

export async function press(button: Locator) {
    await tabTo(button);
    await button.page().keyboard.press('Enter');
}

/** A calendar day in the Philippines, as a date field wants it. */
export function dayFromNow(days: number): string {
    return new Date(Date.now() + days * 86_400_000).toLocaleDateString('en-CA', { timeZone: 'Asia/Manila' });
}

/** Choose from a list by typing the start of an option. */
export async function choose(list: Locator, option: string) {
    await press(list);
    const choice = list.page().getByRole('option', { name: option, exact: true });
    // The list opens on the choice of now. A key pressed before that is lost...
    await expect(list.page().locator('[role="option"]:focus')).toBeVisible();
    await list.page().keyboard.type(option);
    await expect(choice).toBeFocused();
    await list.page().keyboard.press('Enter');
}

/** Press a button that asks first, then agree. */
export async function confirm(button: Locator, answer: string) {
    await press(button);
    await press(button.page().getByRole('alertdialog').getByRole('button', { name: answer, exact: true }));
}

/** No accessibility problem, and nothing wider than the screen. The error page counts only when a test expects it. */
export async function check(page: Page, { isError = false } = {}) {
    // What is still loading is faded on purpose...
    await expect(page.locator('[aria-busy="true"]')).toHaveCount(0);
    // A button halfway through its fade from disabled has colors that nobody reads. One may also start
    // its fade while axe looks, so until then every change of color is there at once...
    await page.evaluate(async () => {
        const still = new CSSStyleSheet();
        still.replaceSync('*, ::before, ::after { transition: none !important }');
        document.adoptedStyleSheets = [...document.adoptedStyleSheets, still];
        await Promise.allSettled(document.getAnimations().map(({ finished }) => finished));
    });
    await page.evaluate(axe.source);
    const found = await page.evaluate(async () => {
        const { violations } = await (window as unknown as { axe: typeof axe }).axe.run(document, {
            runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'],
        });

        return violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.target.join(' ')).join(', ')}`);
    });
    await page.evaluate(() => {
        document.adoptedStyleSheets = document.adoptedStyleSheets.slice(0, -1);
    });
    expect(found, `accessibility of ${page.url()}`).toEqual([]);

    const extra = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(extra, `${page.url()} is wider than the screen`).toBeLessThanOrEqual(0);

    // every-page.spec.ts reads these to find a page that nobody checks...
    const html = await page.evaluate(async () => (await fetch(location.href)).text());
    const component = /"component":"([^"]+)"/.exec(html)?.[1].replaceAll('\\/', '/');
    expect(component, `the page at ${page.url()}`).toBeDefined();
    expect(component === 'Error', `${page.url()} shows an error`).toBe(isError);
    mkdirSync(CHECKED, { recursive: true });
    writeFileSync(`${CHECKED}/${component?.replaceAll('/', '.')}`, '');
}

/** What an authenticator app shows for a key. `ahead` gives the next code, because each code works once. */
export function code(key: string, ahead = 0): string {
    const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bits = Array.from(key.replace(/\s/g, ''), (letter) => letters.indexOf(letter).toString(2).padStart(5, '0'));
    const bytes = bits.join('').match(/.{8}/g) ?? [];
    const step = Buffer.alloc(8);
    step.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000) + ahead));
    const hash = createHmac('sha1', Buffer.from(bytes.map((byte) => Number.parseInt(byte, 2))))
        .update(step)
        .digest();

    return String((hash.readUInt32BE((hash.at(-1) ?? 0) & 15) & 0x7fffffff) % 1_000_000).padStart(6, '0');
}

/** The newest link in an email, which the app writes to its log instead of sending. */
export function emailedLink(path: string): string {
    const log = readFileSync('test-results/server.log', 'utf8').replaceAll('&amp;', '&');
    const links = log.match(new RegExp(`http://[^\\s"<>\\\\]*${path}[^\\s"<>\\\\]*`, 'g')) ?? [];
    const newest = links.at(-1);
    expect(newest, `a link to ${path} in the log`).toBeDefined();

    return newest as string;
}

/** The newest code that opens this booking, from the same log. */
export function emailedCode(reference: string): string {
    const log = readFileSync('test-results/server.log', 'utf8');
    const newest = [...log.matchAll(/Your code is (\d{6})(?:(?!Your code is)[\s\S])*?booking ([A-Z0-9]{8})/g)]
        .filter((found) => found[2] === reference)
        .at(-1);
    expect(newest, `a code for ${reference} in the log`).toBeDefined();

    return (newest as RegExpMatchArray)[1];
}
