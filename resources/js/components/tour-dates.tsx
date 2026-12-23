import { formatDays, formatTime, plural } from '@/lib/format';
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

/** The page where a date is booked, for as many guests as someone chose. */
export function bookPath(id: number, guests: number): string {
    return guests > 1 ? `/book/${id}?guests=${guests}` : `/book/${id}`;
}

/** When a trip leaves and ends, such as "Tue, Jan 5, 2027 to Thu, Jan 7, 2027, leaves at 8:00 AM". */
export function tripTimes(date: { departs_on: string; last_day: string; departure_time: string }): string {
    return `${formatDays(date.departs_on, date.last_day)}, leaves at ${formatTime(date.departure_time)}`;
}
