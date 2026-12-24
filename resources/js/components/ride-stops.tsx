import type { RideDetails } from '@/types';

/** Where a van picks its guests up and drops them off. */
export function RideStops({ ride }: { ride: RideDetails }) {
    const stops = [
        ['Pick-up', ride.pickup_address],
        ['Drop-off', ride.dropoff_address],
        ['Flight', ride.flight_number],
    ].filter(([, text]) => text);

    return stops.length > 0 ? (
        <dl className="grid gap-1">
            {stops.map(([label, text]) => (
                <div key={label} className="flex gap-3">
                    <dt className="w-20 shrink-0">{label}</dt>
                    <dd className="min-w-0 font-medium break-words">{text}</dd>
                </div>
            ))}
        </dl>
    ) : null;
}
