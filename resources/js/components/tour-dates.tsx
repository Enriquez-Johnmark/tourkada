import { formatDay, formatDays, formatTime, plural } from '@/lib/format';
import type { Availability } from '@/types';

const reasons: Record<Exclude<Availability, 'open'>, string> = {
    full: 'Full',
    closed: 'Booking has closed',
    paused: 'Not taking bookings now',
    cancelled: 'Not running',
};

/** How many seats a date has, or why nobody can book it. */
export function seatsText(availability: Availability, seatsLeft: number): string {
    return availability === 'open' ? `${plural(seatsLeft, 'seat')} left` : reasons[availability];
}

const monthName = new Intl.DateTimeFormat('en-PH', { month: 'short', timeZone: 'UTC' });
const weekday = new Intl.DateTimeFormat('en-PH', { weekday: 'short', timeZone: 'UTC' });

/** A date as it stands on a wall calendar. Screen readers get it in one sentence instead. */
export function CalendarDay({ day }: { day: string }) {
    const date = new Date(`${day}T00:00:00Z`);

    return (
        <span className="grid justify-items-center leading-none">
            <span className="sr-only">{formatDay(day)}</span>
            <span aria-hidden="true" className="text-[0.8125rem] font-medium">
                {weekday.format(date)}
            </span>
            <span aria-hidden="true" className="font-display text-3xl font-bold tabular-nums">
                {date.getUTCDate()}
            </span>
            <span aria-hidden="true" className="text-[0.8125rem] font-medium">
                {monthName.format(date)}
            </span>
        </span>
    );
}

/** When a trip leaves and ends, such as "Tue, Jan 5, 2027 to Thu, Jan 7, 2027, leaves at 8:00 AM". */
export function tripTimes(date: { departs_on: string; last_day: string; departure_time: string }): string {
    return `${formatDays(date.departs_on, date.last_day)}, leaves at ${formatTime(date.departure_time)}`;
}
