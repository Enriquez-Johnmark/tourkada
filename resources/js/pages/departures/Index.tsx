import { Link, router } from '@inertiajs/react';
import { DepartureStatusBadge } from '@/components/departure-status';
import { FilterTabs } from '@/components/filter-tabs';
import { SeatCount } from '@/components/seats-left';
import { PackageFilter } from '@/components/package-filter';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime } from '@/lib/format';
import type { Departure, Paginated, Taken } from '@/types';

type Period = 'upcoming' | 'past' | 'cancelled';

const periods = [
    { value: 'upcoming', label: 'Upcoming' },
    { value: 'past', label: 'Past' },
    { value: 'cancelled', label: 'Cancelled' },
];

const emptyText: Record<Period, string> = {
    upcoming: 'No upcoming departures. Create one to put a package on a date.',
    past: 'No past departures yet.',
    cancelled: 'No departures were cancelled.',
};

interface Props {
    departures: Paginated<Departure>;
    seats: Record<string, Taken>;
    /** Departures on their decision date with too few confirmed guests. */
    undecided: number[];
    packages: { id: number; title: string }[];
    package: number | null;
    show: Period;
}

export default function Index({ departures, seats, undecided, packages, package: chosen, show }: Props) {
    const address = (period: string | null, tour: string | null) => {
        const query = new URLSearchParams();

        if (period && period !== 'upcoming') {
            query.set('show', period);
        }

        if (tour) {
            query.set('package', tour);
        }

        return query.size > 0 ? `/departures?${query}` : '/departures';
    };

    return (
        <PortalLayout
            title="Departures"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link
                            href={chosen === null ? '/departures/calendar' : `/departures/calendar?package=${chosen}`}
                        >
                            Calendar
                        </Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/schedules">Schedules</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/blackout-dates">Blackout dates</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/vehicles">Vans and boats</Link>
                    </Button>
                    <Button asChild>
                        <Link href="/departures/create">New departure</Link>
                    </Button>
                </>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Departures to show"
                    current={show}
                    options={periods}
                    href={(value) => address(value, chosen === null ? null : String(chosen))}
                />
                <PackageFilter packages={packages} value={chosen} onChange={(id) => router.get(address(show, id))} />
            </div>
            {departures.data.length === 0 ? (
                <p className="text-muted-foreground">{chosen === null ? emptyText[show] : 'No departures match.'}</p>
            ) : (
                <>
                    <div className="rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Departure</TableHead>
                                    <TableHead>Status</TableHead>
                                    <TableHead className="text-right">Guests</TableHead>
                                    <TableHead className="hidden sm:table-cell">Decision date</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {departures.data.map((departure) => (
                                    <TableRow key={departure.id}>
                                        <TableCell className="whitespace-normal">
                                            <Link
                                                href={`/departures/${departure.id}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {departure.tour_package.title}
                                            </Link>
                                            <p className="text-muted-foreground">
                                                {formatDay(departure.departs_on)},{' '}
                                                {formatTime(departure.departure_time, departure.time_zone)}
                                            </p>
                                        </TableCell>
                                        <TableCell>
                                            <DepartureStatusBadge status={departure.status} />
                                            {departure.is_private && <p className="mt-1 text-xs">Private</p>}
                                            {departure.is_moving && (
                                                <p className="mt-1 text-xs">Asking guests to move</p>
                                            )}
                                            {undecided.includes(departure.id) && (
                                                <p className="mt-1 text-xs font-medium">Needs a decision</p>
                                            )}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            <SeatCount seats={seats[departure.id]} departure={departure} />
                                        </TableCell>
                                        <TableCell className="hidden sm:table-cell">
                                            {formatDay(departure.decision_on)}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <p className="text-sm text-muted-foreground">
                        Times are Philippine time. Guests shows the seats taken, confirmed or held, out of the capacity.
                    </p>
                </>
            )}
            <Pagination page={departures} />
        </PortalLayout>
    );
}
