import { Link } from '@inertiajs/react';
import { ChevronRight } from 'lucide-react';
import { useEffect } from 'react';
import { PortalLayout } from '@/layouts/portal-layout';
import { keepPage } from '@/lib/kept-pages';
import { formatDay, formatTime, plural, telLink } from '@/lib/format';
import { RideStops } from '@/components/ride-stops';
import type { RideDetails } from '@/types';

/** Who a driver picks up. */
interface Pickup extends RideDetails {
    name: string;
    contact_number: string | null;
    guests: number;
}

interface Trip {
    id: number;
    title: string;
    meeting_point: string | null;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
    /** From the day before the ride. */
    ride: Pickup | null;
}

interface Props {
    departures: Trip[];
    today: string;
    kept_until: string | null;
}

export default function Home({ departures, today, kept_until }: Props) {
    useEffect(() => {
        if (kept_until) {
            void keepPage('/portal');
        }
    }, [kept_until]);

    const groups = [
        { title: 'Today', trips: departures.filter((trip) => trip.departs_on <= today && today <= trip.last_day) },
        { title: 'Coming up', trips: departures.filter((trip) => trip.departs_on > today) },
        { title: 'Not completed yet', trips: departures.filter((trip) => trip.last_day < today) },
    ].filter((group) => group.trips.length > 0);

    return (
        <PortalLayout title="Your departures">
            {groups.length === 0 ? (
                <p className="text-muted-foreground">You run no departures now. A Manager assigns them to you.</p>
            ) : (
                groups.map(({ title, trips }) => (
                    <section key={title} className="grid gap-3">
                        <h2 className="font-semibold">{title}</h2>
                        <ul className="divide-y rounded-lg border bg-card">
                            {trips.map((trip) => (
                                <li key={trip.id}>
                                    <Link
                                        href={`/departures/${trip.id}/check-in`}
                                        className="flex min-h-16 items-center justify-between gap-4 px-4 py-3 hover:bg-accent"
                                    >
                                        <span className="grid gap-0.5">
                                            <span className="font-semibold">{trip.title}</span>
                                            <span>
                                                {formatDay(trip.departs_on)},{' '}
                                                {formatTime(trip.departure_time, trip.time_zone)}
                                            </span>
                                            {!trip.ride && trip.meeting_point && (
                                                <span className="text-sm">{trip.meeting_point}</span>
                                            )}
                                        </span>
                                        <ChevronRight aria-hidden className="size-5 shrink-0" />
                                    </Link>
                                    {trip.ride && <Pickup ride={trip.ride} />}
                                </li>
                            ))}
                        </ul>
                    </section>
                ))
            )}
            {groups.length > 0 && <p className="text-sm text-muted-foreground">Times are Philippine time.</p>}
        </PortalLayout>
    );
}

function Pickup({ ride }: { ride: Pickup }) {
    return (
        <div className="grid gap-2 px-4 pb-4">
            <p className="font-medium">
                {ride.name}, {plural(ride.guests, 'guest')}
            </p>
            <RideStops ride={ride} />
            {ride.contact_number && (
                <a
                    href={telLink(ride.contact_number)}
                    className="flex min-h-11 w-fit items-center font-medium underline underline-offset-4"
                >
                    Call {ride.contact_number}
                </a>
            )}
        </div>
    );
}
