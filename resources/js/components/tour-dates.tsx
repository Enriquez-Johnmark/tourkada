import { formatDay, formatDays, formatTime, plural } from '@/lib/format';
import type { Availability, SaleDate } from '@/types';

const reasons: Record<Exclude<Availability, 'open' | 'not_yet'>, string> = {
    full: 'Full',
    closed: 'Booking has closed',
    paused: 'Not taking bookings now',
    cancelled: 'Not running',
};

/** How many seats a date has, or why nobody can book it. */
export function seatsText({
    availability,
    seats_left,
    opens_on,
}: Pick<SaleDate, 'availability' | 'seats_left' | 'opens_on'>): string {
    switch (availability) {
        case 'open':
            return `${plural(seats_left, 'seat')} left`;
        case 'not_yet':
            return opens_on ? `Booking opens on ${formatDay(opens_on)}` : 'Booking opens later';
        default:
            return reasons[availability];
    }
}

/** The page where a date is booked, for as many guests as someone chose. */
export function bookPath(id: number, guests: number): string {
    return guests > 1 ? `/book/${id}?guests=${guests}` : `/book/${id}`;
}

/** When a trip leaves and ends, such as "Tue, Jan 5, 2027 to Thu, Jan 7, 2027, leaves at 8:00 AM". */
export function tripTimes(
    date: { departs_on: string; last_day: string; departure_time: string; time_zone: string },
    begins = 'leaves at',
): string {
    return `${formatDays(date.departs_on, date.last_day)}, ${begins} ${formatTime(date.departure_time, date.time_zone)}`;
}
