import { Link } from '@inertiajs/react';
import { ChevronRight } from 'lucide-react';
import { useEffect } from 'react';
import { PortalLayout } from '@/layouts/portal-layout';
import { keepPage } from '@/lib/kept-pages';
import { formatDay, formatTime } from '@/lib/format';

interface Trip {
    id: number;
    title: string;
    meeting_point: string | null;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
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
                                            {trip.meeting_point && (
                                                <span className="text-sm">{trip.meeting_point}</span>
                                            )}
                                        </span>
                                        <ChevronRight aria-hidden className="size-5 shrink-0" />
                                    </Link>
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
