import type { ItineraryDay, Meal, Stop } from '@/types';

export const STOPS_A_DAY = 10;

export const mealNames: Record<Meal, string> = { breakfast: 'Breakfast', lunch: 'Lunch', dinner: 'Dinner' };

const and = new Intl.ListFormat('en', { type: 'conjunction' });

/** "Breakfast and lunch", in the order of the day. */
export function describeMeals(meals: Meal[]): string {
    const names = (Object.keys(mealNames) as Meal[]).filter((meal) => meals.includes(meal));
    const text = and.format(names.map((meal) => mealNames[meal].toLowerCase()));

    return text.charAt(0).toUpperCase() + text.slice(1);
}

/** What a trip has, for the line under its title. A trip that comes back to a place goes there once. */
export function countRoute(days: ItineraryDay[]) {
    return {
        places: new Set(days.flatMap(({ stops }) => stops.map(({ name }) => name.trim().toLowerCase()))).size,
        meals: days.reduce((sum, { meals }) => sum + meals.length, 0),
        nights: days.filter(({ stay }) => stay?.trim()).length,
    };
}

/** The first number of each day, because stops are numbered through the whole trip. */
export function firstNumbers(days: Pick<ItineraryDay, 'stops'>[]): number[] {
    let next = 1;

    return days.map(({ stops }) => {
        const first = next;
        next += stops.length;

        return first;
    });
}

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

let places: Promise<Place[]> | undefined;

/** Towns, islands, beaches and sights of the Philippines. */
export function loadPlaces(): Promise<Place[]> {
    places ??= import('../../maps/places.json').then(({ default: rows }) =>
        (rows as [string, number, number, number][]).map(([label, length, latitude, longitude]) => ({
            label,
            name: label.slice(0, length),
            latitude,
            longitude,
            words: plain(label),
        })),
    );
    // A lost connection may be back at the next try...
    places.catch(() => (places = undefined));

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
export function readPosition(text: string): Stop | { problem: string } | null {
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

    if (!(latitude >= 4.2 && latitude <= 21.4 && longitude >= 116 && longitude <= 127.2)) {
        return { problem: 'This position is outside the Philippines.' };
    }

    const name = /\/place\/([^/@]+)/.exec(address)?.[1]?.replaceAll('+', ' ').trim() ?? '';

    return { name: /[°]|^[-\d., ]+$/.test(name) ? '' : name.slice(0, 80), latitude, longitude };
}
