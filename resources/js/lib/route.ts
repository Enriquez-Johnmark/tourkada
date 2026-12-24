import type { ItineraryDay, Meal } from '@/types';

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
