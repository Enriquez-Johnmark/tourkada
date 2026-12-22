import { readdirSync } from 'node:fs';
import { CHECKED, expect, test } from './support';

test('every page was checked', () => {
    const pages = readdirSync('resources/js/pages', { recursive: true, encoding: 'utf8' })
        .filter((file) => file.endsWith('.tsx'))
        .map((file) => file.replace('.tsx', '').replaceAll('/', '.'));

    // A page is missing here? Open it in pages.spec.ts, or check it at the end of a task in tasks.spec.ts.
    expect(pages.filter((page) => !readdirSync(CHECKED).includes(page))).toEqual([]);
});
