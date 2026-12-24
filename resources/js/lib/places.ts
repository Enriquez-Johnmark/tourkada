import type { Stop } from '@/types';

export interface Place {
    label: string;
    name: string;
    latitude: number;
    longitude: number;
    /** For the search: small letters without accents. */
    words: string;
}

const plain = (text: string) =>
    text
        .normalize('NFD')
        .replace(/\p{M}/gu, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, ' ')
        .trim();

type Row = [string, number, number, number];

const countries = import.meta.glob<Row[]>('../../maps/places/*.json', { import: 'default' });
const loading = new Map<string, Promise<Place[]>>();

/** Towns, islands, beaches and sights of the Philippines, or the towns and sights of another country. */
export function loadPlaces(country: string): Promise<Place[]> {
    const file =
        country === 'PH'
            ? () => import('../../maps/places.json').then(({ default: rows }) => rows as Row[])
            : (countries[`../../maps/places/${country}.json`] ?? (async () => []));
    const places =
        loading.get(country) ??
        file().then((rows) =>
            rows.map(([label, length, latitude, longitude]) => ({
                label,
                name: label.slice(0, length),
                latitude,
                longitude,
                words: plain(label),
            })),
        );
    // A lost connection may be back at the next try...
    places.catch(() => loading.delete(country));
    loading.set(country, places);

    return places;
}

/** The best matches first. Every word has to start a word of the place, so "anda boh" finds Anda in Bohol. */
export function findPlaces(places: Place[], text: string, count = 8): Place[] {
    const wanted = plain(text);

    if (wanted.length < 2) {
        return [];
    }

    const parts = wanted.split(' ');
    const matches = places.filter(({ words }) => parts.every((part) => ` ${words}`.includes(` ${part}`)));
    const [first, rest] = [true, false].map((starts) =>
        matches.filter(({ words }) => words.startsWith(wanted) === starts),
    );

    return [...(first ?? []), ...(rest ?? [])].slice(0, count);
}

const number = '(-?\\d{1,3}(?:\\.\\d+)?)';
const positions = [
    // The place itself comes before the middle of the screen...
    new RegExp(`!3d${number}!4d${number}`),
    new RegExp(`[?&](?:q|ll|query|destination)=(?:loc:)?${number},\\s*\\+?${number}`),
    new RegExp(`@${number},${number}`),
    new RegExp(`^\\(?${number}\\s*,\\s*${number}\\)?$`),
];

/** A position copied from Google Maps: two numbers, or the address of a page. */
export function readPosition(text: string, country: string): Stop | { problem: string } | null {
    let address = text.trim();

    try {
        address = decodeURIComponent(address);
    } catch {
        // It has a % that means nothing...
    }

    if (/^https?:\/\/(maps\.app\.)?goo\.gl\//.test(address)) {
        return {
            problem:
                "A short link doesn't say where the place is. Open it, then copy the long address of the page, or the two numbers of the position.",
        };
    }

    const found = positions.map((position) => position.exec(address)).find(Boolean);

    if (!found) {
        return null;
    }

    const [latitude, longitude] = [Number(found[1]), Number(found[2])];

    if (Math.abs(latitude) > 90 || Math.abs(longitude) > 180) {
        return { problem: 'There is no such position.' };
    }

    if (country === 'PH' && !(latitude >= 4.2 && latitude <= 21.4 && longitude >= 116 && longitude <= 127.2)) {
        return { problem: 'This position is outside the Philippines.' };
    }

    const name = /\/place\/([^/@]+)/.exec(address)?.[1]?.replaceAll('+', ' ').trim() ?? '';

    return { name: /[°]|^[-\d., ]+$/.test(name) ? '' : name.slice(0, 80), latitude, longitude };
}
