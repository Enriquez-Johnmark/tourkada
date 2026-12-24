import { Link } from '@inertiajs/react';
import { formatDay, formatTime } from '@/lib/format';

export interface OtherTrip {
    id: number;
    title: string;
    departs_on: string;
    departure_time: string;
    time_zone: string;
}

/** Warns that someone or something is on another trip on the same days. */
export function OtherTrips({ trips, start }: { trips: OtherTrip[]; start: string }) {
    return trips.map((trip) => (
        <p key={trip.id} className="pb-1 pl-12 text-sm">
            {start}{' '}
            <Link href={`/departures/${trip.id}/edit`} className="underline underline-offset-4">
                {trip.title}
            </Link>
            , which leaves {formatDay(trip.departs_on)}, {formatTime(trip.departure_time, trip.time_zone)}.
        </p>
    ));
}
