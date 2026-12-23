// Shows a kept trip when there is no signal. The pages choose what is kept (resources/js/lib/kept-pages.ts), and this
// only reads it.
const PATIENCE = 8000;
const KEPT = /^\/(portal|departures\/\d+\/check-in)$/;
const NEVER_CHANGES = /^\/(build\/assets|fonts|pictures)\//;

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));

self.addEventListener('fetch', (event) => {
    const { request } = event;
    const url = new URL(request.url);

    if (request.method !== 'GET' || url.origin !== self.location.origin) {
        return;
    }

    if (NEVER_CHANGES.test(url.pathname)) {
        event.respondWith(kept(url.pathname).then((found) => found ?? fetch(request)));
    } else if (KEPT.test(url.pathname) && !request.headers.has('x-keep')) {
        event.respondWith(page(request, url.pathname));
    }
});

const kept = (path) => caches.match(path, { ignoreVary: true });

/** The page of now. When that fails or takes too long, the kept one. */
async function page(request, path) {
    // A visit inside the app only asks for the data of the page...
    const isVisit = request.headers.has('x-inertia');
    const found = request.headers.has('x-inertia-partial-data')
        ? undefined
        : await kept(isVisit ? `/kept${path}` : path);

    if (!found || Number(found.headers.get('x-keep-until')) < Date.now()) {
        return fetch(request);
    }

    let timer;
    const late = new Promise((_, reject) => {
        timer = setTimeout(() => reject(new Error('No signal')), PATIENCE);
    });

    try {
        return await Promise.race([fetch(request), late]);
    } catch {
        return found;
    } finally {
        clearTimeout(timer);
    }
}
