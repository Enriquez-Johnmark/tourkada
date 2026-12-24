import type { RideDetails } from '@/types';

/** The places of a ride that are known, each with its name. */
export function rideStops(ride: RideDetails | null): [string, string][] {
    const stops: [string, string | null | undefined][] = [
        ['Pick-up', ride?.pickup_address],
        ['Drop-off', ride?.dropoff_address],
        ['Flight', ride?.flight_number],
    ];

    return stops.filter((stop): stop is [string, string] => Boolean(stop[1]));
}

/** Where a van picks its guests up and drops them off. */
export function RideStops({ ride }: { ride: RideDetails }) {
    const stops = rideStops(ride);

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
