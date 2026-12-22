import type { Departure, Taken } from '@/types';

/** How full a departure is, in words. */
export function SeatsLeft({ seats, capacity }: { seats: Taken; capacity: number }) {
    return (
        <p className="tabular-nums">
            <strong className="font-semibold">{leftText(capacity - seats.confirmed - seats.held)}</strong>
            <span className="block text-sm text-muted-foreground">
                {seats.confirmed} confirmed, {seats.held} held, {capacity} in all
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
