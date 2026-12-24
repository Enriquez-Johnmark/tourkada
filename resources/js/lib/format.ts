import type { BookingSource, Discount, HiddenBecause, Role, TripReach } from '@/types';

const pesos = new Intl.NumberFormat('en-PH', { style: 'currency', currency: 'PHP' });

const philippineTime = new Intl.DateTimeFormat('en-PH', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Manila',
});

export const roleNames: Record<Role, string> = {
    platform_admin: 'Tourkada team',
    admin: 'Admin',
    manager: 'Manager',
    field_staff: 'Field staff',
    agent: 'Agent',
    support: 'Tourkada support',
};

export const sourceNames: Record<BookingSource, string> = {
    walk_in: 'Walk-in',
    phone: 'Phone call',
    social_media: 'Social media',
    email: 'Email',
    website: 'Booking site',
    agent: 'Agent',
    imported: 'Brought along from before',
};

export const hiddenReasons: Record<HiddenBecause, string> = {
    offensive: 'Offensive words',
    private_details: 'Private details of someone',
    other_subject: 'Not about the trip',
    guest_asked: 'The guest asked for it',
};

export const reachNames: Record<TripReach, string> = {
    one_area: 'One area',
    one_country: 'One country',
    several_countries: 'Several countries',
};

/** The standard price has no name of its own. */
export function rateName(name: string | null): string {
    return name ?? 'Standard';
}

export function plural(count: number, one: string, many = `${one}s`): string {
    return `${count} ${count === 1 ? one : many}`;
}

export function formatPesos(centavos: number): string {
    return pesos.format(centavos / 100);
}

/** A price in a list or a heading, without ".00" when there are no centavos. */
export function formatPrice(centavos: number): string {
    return formatPesos(centavos).replace(/\.00$/, '');
}

export function formatDiscount({ kind, amount }: Discount): string {
    return kind === 'percent' ? `${amount}% off` : `${formatPesos(amount)} off`;
}

const philippineDate = new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeZone: 'Asia/Manila' });

export function formatDate(timestamp: string): string {
    return philippineDate.format(new Date(timestamp));
}

export function formatDateTime(timestamp: string): string {
    return philippineTime.format(new Date(timestamp));
}

const calendarDay = new Intl.DateTimeFormat('en-PH', {
    weekday: 'short',
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    timeZone: 'UTC',
});

const clockTime = new Intl.DateTimeFormat('en-PH', { hour: 'numeric', minute: '2-digit', timeZone: 'UTC' });

/** Show a calendar day such as "2027-01-05". It is already a day in the Philippines, so no time zone applies. */
export function formatDay(day: string): string {
    return calendarDay.format(new Date(`${day}T00:00:00Z`));
}

const shortDay = new Intl.DateTimeFormat('en-PH', {
    weekday: 'short',
    month: 'short',
    day: 'numeric',
    timeZone: 'UTC',
});

/** A calendar day where space is short, such as "Sun, Jan 5". */
export function formatShortDay(day: string): string {
    return shortDay.format(new Date(`${day}T00:00:00Z`));
}

/** Whose clock it is, such as "Philippine time" or "Tokyo time". */
export function zoneName(zone: string): string {
    return zone === 'Asia/Manila' ? 'Philippine time' : `${zone.split('/').pop()!.replaceAll('_', ' ')} time`;
}

/** Show a time of day such as "08:00". With a zone, a time abroad says whose it is. */
export function formatTime(time: string, zone = 'Asia/Manila'): string {
    const text = clockTime.format(new Date(`2000-01-01T${time}:00Z`));

    return zone === 'Asia/Manila' ? text : `${text} ${zoneName(zone)}`;
}

const weekdayNames = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];

/** The days of the week as schedules store them, from 1 for Monday to 7 for Sunday. */
export const weekdays = weekdayNames.map((name, index) => ({ value: index + 1, name }));

/** Show the days a schedule runs, such as "Mon, Wed, Fri". */
export function formatWeekdays(days: number[]): string {
    if (days.length === 7) {
        return 'Every day';
    }

    return weekdays
        .filter(({ value }) => days.includes(value))
        .map(({ name }) => name.slice(0, 3))
        .join(', ');
}

/** Show one or more days, such as "Mon, Jan 4, 2027" or "Mon, Jan 4, 2027 to Fri, Jan 8, 2027". */
export function formatDays(first: string, last: string): string {
    return first === last ? formatDay(first) : `${formatDay(first)} to ${formatDay(last)}`;
}

export function daysBefore(day: string, days: number): string {
    const date = new Date(`${day}T00:00:00Z`);
    date.setUTCDate(date.getUTCDate() - days);

    return date.toISOString().slice(0, 10);
}

/** Read an amount such as "2,500.50" as whole centavos, or null when it isn't one. */
export function parsePesos(text: string): number | null {
    const match = /^(\d+)(?:\.(\d{0,2}))?$/.exec(text.replace(/[,\s₱]/g, ''));

    return match ? Number(match[1]) * 100 + Number((match[2] ?? '').padEnd(2, '0')) : null;
}

/** Where a trip goes unless someone says otherwise. */
export const HOME = 'PH';

/** Shorter than the official names. `src/countries.rs` has the same ones. */
const shortCountryNames: Record<string, string> = { HK: 'Hong Kong', MO: 'Macao', MM: 'Myanmar', PS: 'Palestine' };
const countryNames = new Intl.DisplayNames(['en'], { type: 'region' });

/** The Philippines first, and then by name. */
export function inOrder(codes: string[]): { code: string; name: string }[] {
    return codes
        .map((code) => ({ code, name: countryName(code) }))
        .sort(
            (one, other) =>
                Number(other.code === HOME) - Number(one.code === HOME) || one.name.localeCompare(other.name, 'en'),
        );
}

/** Show a country code such as "PH" as its name. */
export function countryName(code: string): string {
    return shortCountryNames[code] ?? countryNames.of(code) ?? code;
}

const birthday = new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeZone: 'UTC' });

export function formatBirthday(day: string): string {
    return birthday.format(new Date(`${day}T00:00:00Z`));
}

const calendarMonth = new Intl.DateTimeFormat('en-PH', { month: 'long', year: 'numeric', timeZone: 'UTC' });

/** The address that calls a number. */
export function telLink(number: string): string {
    return `tel:${number.replace(/[^\d+]/g, '')}`;
}

/** Show a month such as "2027-01", or the month of a day such as "2027-01-05". */
export function formatMonth(month: string): string {
    return calendarMonth.format(new Date(`${month.slice(0, 7)}-01T00:00:00Z`));
}

/** How long something takes, such as "1 hour 30 minutes". */
export function formatMinutes(minutes: number): string {
    const parts = [
        minutes >= 60 && plural(Math.floor(minutes / 60), 'hour'),
        minutes % 60 > 0 && plural(minutes % 60, 'minute'),
    ];

    return parts.filter(Boolean).join(' ') || 'No time';
}
