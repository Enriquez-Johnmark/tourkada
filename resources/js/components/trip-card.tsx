import type { ReactNode } from 'react';
import { formatDay, formatTime, zoneName } from '@/lib/format';
import type { Trip } from '@/types';

/** The departure that an agent's page is about. */
export function TripCard({ trip, children }: { trip: Trip; children?: ReactNode }) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3">
            <p>
                <strong className="font-semibold">{trip.title}</strong>
                <span className="block text-sm text-muted-foreground">
                    {formatDay(trip.departs_on)}, {formatTime(trip.departure_time)} {zoneName(trip.time_zone)}
                </span>
                {trip.meeting_point && (
                    <span className="block text-sm text-muted-foreground">Meeting point: {trip.meeting_point}</span>
                )}
            </p>
            {children}
        </div>
    );
}
