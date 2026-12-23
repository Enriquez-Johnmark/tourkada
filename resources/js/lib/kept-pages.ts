/**
 * Pages that stay on the phone, so a guide can work where there is no signal. Each has its own cache with everything it
 * needs, and `public/offline.js` shows it.
 */
const PREFIX = 'trip:';
/** Kept pages are read again when someone opens any page, but not more often than this. */
const REFRESH_AFTER = 60_000;
let refreshedAt = 0;

const isSupported = () => typeof window !== 'undefined' && 'caches' in window && 'serviceWorker' in navigator;

/** Read a page again and keep it, or forget it when the server says that it may not be kept any more. */
export async function keepPage(path: string): Promise<void> {
    if (!isSupported()) {
        return;
    }

    // Opened before the page is read. When someone signs out meanwhile, this cache is deleted, and what we still write to
    // it is gone with it...
    const cache = await caches.open(PREFIX + path);
    let response: Response;

    try {
        response = await fetch(path, { headers: { 'x-keep': 'yes' } });
    } catch {
        return;
    }

    const html = await response.text();
    const data = new DOMParser().parseFromString(html, 'text/html');
    const page = data.querySelector('script[data-page]')?.textContent;
    const until: unknown = page && !response.redirected && response.ok ? JSON.parse(page).props.kept_until : null;

    // The server may be out of order for a moment, which says nothing about the trip...
    if (response.status >= 500) {
        return;
    }

    if (!page || typeof until !== 'string') {
        await caches.delete(PREFIX + path);

        return;
    }

    await navigator.serviceWorker.register('/offline.js');
    const headers = (from: HeadersInit) => {
        const all = new Headers(from);
        all.set('x-keep-until', String(Date.parse(until)));

        return all;
    };
    const files = new Set(
        [
            ...[...data.querySelectorAll('script[src], link[href]')]
                .map((file) => file.getAttribute('src') ?? file.getAttribute('href'))
                .map((file) => new URL(file as string, window.location.href)),
            // Pictures and fonts that the page loaded by itself...
            ...performance.getEntriesByType('resource').map((entry) => new URL(entry.name)),
        ]
            .filter((file) => file.origin === window.location.origin)
            .map((file) => file.pathname)
            .filter((file) => /^\/(build\/assets|fonts|pictures)\//.test(file)),
    );

    for (const request of await cache.keys()) {
        const file = new URL(request.url).pathname;

        if (file.startsWith('/build/') && !files.has(file)) {
            await cache.delete(request);
        }
    }

    for (const file of files) {
        if (!(await cache.match(file))) {
            await cache.add(file).catch(() => undefined);
        }
    }

    await cache.put(path, new Response(html, { headers: headers(response.headers) }));
    await cache.put(
        `/kept${path}`,
        new Response(page, { headers: headers({ 'content-type': 'application/json', 'x-inertia': 'true' }) }),
    );
}

/** Read every kept page again, so the phone forgets a trip that is over. */
export async function refreshKeptPages(): Promise<void> {
    if (!isSupported() || Date.now() - refreshedAt < REFRESH_AFTER) {
        return;
    }

    refreshedAt = Date.now();

    for (const path of await keptPaths()) {
        const page = await caches.match(path);

        if (Number(page?.headers.get('x-keep-until')) < Date.now()) {
            // Only the page, because its cache may be waiting for a new one...
            const cache = await caches.open(PREFIX + path);
            await Promise.all([cache.delete(path), cache.delete(`/kept${path}`)]);
        }

        await keepPage(path);
    }
}

/** Nothing about guests stays behind for whoever uses the phone next. */
export async function forgetKeptPages(): Promise<void> {
    if (isSupported()) {
        await Promise.all((await keptPaths()).map((path) => caches.delete(PREFIX + path)));
    }
}

async function keptPaths(): Promise<string[]> {
    return (await caches.keys()).filter((name) => name.startsWith(PREFIX)).map((name) => name.slice(PREFIX.length));
}
