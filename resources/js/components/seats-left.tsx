import { plural } from '@/lib/format';
import type { Departure, Taken } from '@/types';

interface Props {
    seats: Taken;
    departure: Departure;
}

/** How full a departure is, in words. Nobody else can take a seat beside a group that has the boat or van to itself. */
export function SeatsLeft({ seats, departure: { capacity, boat_id } }: Props) {
    const taken = seats.confirmed + seats.held;

    return (
        <p className="tabular-nums">
            <strong className="font-semibold">
                {boat_id === null || taken > capacity ? leftText(capacity - taken) : plural(taken, 'guest')}
            </strong>
            <span className="block text-sm text-muted-foreground">
                {boat_id === null || taken > capacity
                    ? `${seats.confirmed} confirmed, ${seats.held} held, ${capacity} in all`
                    : seats.held > 0
                      ? 'On hold'
                      : 'Confirmed'}
            </span>
        </p>
    );
}

/** The seats taken in a list of departures. One nobody has booked is missing from `seats`. */
export function SeatCount({ seats, departure }: { seats?: Taken; departure: Departure }) {
    const taken = (seats?.confirmed ?? 0) + (seats?.held ?? 0);
    const left = departure.capacity - taken;

    return (
        <>
            {taken} of {departure.capacity}
            <span className="block text-xs text-muted-foreground">Minimum {departure.min_pax}</span>
            {left <= 0 && <span className="block text-xs font-medium">{left < 0 ? 'Over capacity' : 'Full'}</span>}
        </>
    );
}

export function leftText(left: number): string {
    if (left < 0) {
        return `Over capacity by ${-left}`;
    }

    if (left === 0) {
        return 'Full';
    }

    return left === 1 ? '1 seat left' : `${left} seats left`;
}
