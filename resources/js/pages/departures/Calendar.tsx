import { Link, router } from '@inertiajs/react';
import { cn } from 'cn';
import { DepartureStatusBadge } from '@/components/departure-status';
import { PackageFilter } from '@/components/package-filter';
import { SeatCount } from '@/components/seats-left';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { daysBefore, formatDay, formatMonth, formatTime, weekdays } from '@/lib/format';
import type { BlackoutDate, Departure, Taken } from '@/types';

interface Props {
    departures: Departure[];
    seats: Record<string, Taken>;
    blackouts: BlackoutDate[];
    packages: { id: number; title: string }[];
    package: number | null;
    first: string;
    last: string;
    today: string;
    previous_month: string;
    next_month: string;
}

interface Day {
    date: string;
    departures: Departure[];
    blackout?: BlackoutDate;
}

export default function Calendar(props: Props) {
    const { departures, seats, blackouts, packages, first, last, today, previous_month, next_month } = props;
    const chosen = props.package;
    const address = (path: string, query: Record<string, string | null>) => {
        const filled = Object.entries(query).filter((entry): entry is [string, string] => entry[1] !== null);

        return filled.length > 0 ? `${path}?${new URLSearchParams(filled)}` : path;
    };
    const month = (value: string | null, tour = chosen === null ? null : String(chosen)) =>
        address('/departures/calendar', { month: value, package: tour });
    const days = daysFrom(first, last).map((date): Day => ({
        date,
        departures: departures.filter((departure) => departure.departs_on === date),
        blackout: blackouts.find((blackout) => blackout.starts_on <= date && date <= blackout.ends_on),
    }));
    const busyDays = days.filter((day) => day.departures.length > 0 || day.blackout);
    // Weeks start on Monday, as on the schedule form...
    const blanks = (new Date(`${first}T00:00:00Z`).getUTCDay() + 6) % 7;
    const cells: (Day | null)[] = [...Array<null>(blanks).fill(null), ...days];
    const weeks = Array.from({ length: Math.ceil(cells.length / 7) }, (_, week) =>
        Array.from({ length: 7 }, (_, day) => cells[week * 7 + day] ?? null),
    );

    return (
        <PortalLayout
            title="Departure calendar"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={address('/departures', { package: chosen === null ? null : String(chosen) })}>
                            Show as a list
                        </Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/cancelled-days/create">Cancel a day</Link>
                    </Button>
                    <Button asChild>
                        <Link href="/departures/create">New departure</Link>
                    </Button>
                </>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-wrap items-center gap-2">
                    <h2 className="min-w-36 text-lg font-semibold">{formatMonth(first)}</h2>
                    <Button variant="outline" asChild>
                        <Link
                            href={month(previous_month)}
                            aria-label={`Previous month, ${formatMonth(previous_month)}`}
                        >
                            Previous
                        </Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href={month(next_month)} aria-label={`Next month, ${formatMonth(next_month)}`}>
                            Next
                        </Link>
                    </Button>
                    {(today < first || today > last) && (
                        <Button variant="ghost" asChild>
                            <Link href={month(null)}>This month</Link>
                        </Button>
                    )}
                </div>
                <PackageFilter
                    packages={packages}
                    value={chosen}
                    onChange={(id) => router.get(month(first.slice(0, 7), id))}
                />
            </div>
            <table className="hidden w-full table-fixed border-collapse bg-card text-sm lg:table">
                <caption className="sr-only">Departures in {formatMonth(first)}</caption>
                <thead>
                    <tr>
                        {weekdays.map(({ value, name }) => (
                            <th key={value} scope="col" className="border px-2 py-1.5 text-left font-medium">
                                <abbr title={name} className="no-underline">
                                    {name.slice(0, 3)}
                                </abbr>
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {weeks.map((week, index) => (
                        <tr key={week.find(Boolean)?.date ?? index}>
                            {week.map((day, position) =>
                                day === null ? (
                                    <td key={`empty-${position}`} className="border bg-muted" />
                                ) : (
                                    <td
                                        key={day.date}
                                        className={cn('h-24 border p-1 align-top', day.blackout && 'bg-muted')}
                                    >
                                        <DayNumber date={day.date} isToday={day.date === today} />
                                        {day.blackout && <p className="px-1 text-xs">{day.blackout.reason}</p>}
                                        <ul className="grid gap-1">
                                            {day.departures.map((departure) => (
                                                <li key={departure.id}>
                                                    <Link
                                                        href={`/departures/${departure.id}/edit`}
                                                        className={cn(
                                                            'block rounded-sm border px-1.5 py-1 text-xs hover:bg-accent',
                                                            departure.status === 'draft' && 'border-dashed',
                                                        )}
                                                    >
                                                        <span className="line-clamp-2 font-medium">
                                                            {departure.tour_package.title}
                                                        </span>
                                                        <span className="block text-muted-foreground tabular-nums">
                                                            {formatTime(departure.departure_time, departure.time_zone)}
                                                            {departure.status === 'draft' && ', draft'}
                                                        </span>
                                                        <span className="block tabular-nums">
                                                            <SeatCount
                                                                seats={seats[departure.id]}
                                                                departure={departure}
                                                            />
                                                        </span>
                                                    </Link>
                                                </li>
                                            ))}
                                        </ul>
                                    </td>
                                ),
                            )}
                        </tr>
                    ))}
                </tbody>
            </table>
            {busyDays.length === 0 ? (
                <p className="text-muted-foreground">
                    {chosen === null ? 'Nothing runs in this month.' : 'No departures match.'}
                </p>
            ) : (
                <ol className="grid gap-4 lg:hidden">
                    {busyDays.map((day) => (
                        <li key={day.date} className="grid gap-2">
                            <h3 className="text-sm font-semibold">
                                {formatDay(day.date)}
                                {day.date === today && ' (today)'}
                            </h3>
                            {day.blackout && (
                                <p className="rounded-md border bg-muted px-3 py-2 text-sm">
                                    Blackout date: {day.blackout.reason}
                                </p>
                            )}
                            {day.departures.length > 0 && (
                                <ul className="divide-y rounded-lg border bg-card">
                                    {day.departures.map((departure) => (
                                        <li key={departure.id}>
                                            <Link
                                                href={`/departures/${departure.id}/edit`}
                                                className="flex min-h-11 items-start justify-between gap-4 px-4 py-3 text-sm hover:bg-accent"
                                            >
                                                <span className="grid justify-items-start gap-1">
                                                    <span className="font-medium">{departure.tour_package.title}</span>
                                                    <span className="text-muted-foreground">
                                                        {formatTime(departure.departure_time, departure.time_zone)}
                                                    </span>
                                                    <DepartureStatusBadge status={departure.status} />
                                                </span>
                                                <span className="shrink-0 text-right tabular-nums">
                                                    <SeatCount seats={seats[departure.id]} departure={departure} />
                                                </span>
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </li>
                    ))}
                </ol>
            )}
            <p className="text-sm text-muted-foreground">
                Times are Philippine time. The numbers are the seats taken, confirmed or held, out of the capacity.
                Cancelled departures are in the list.
            </p>
        </PortalLayout>
    );
}

function DayNumber({ date, isToday }: { date: string; isToday: boolean }) {
    return (
        <p className="p-1">
            <time
                dateTime={date}
                aria-current={isToday ? 'date' : undefined}
                className={cn(
                    'inline-block min-w-6 rounded-sm text-center text-xs tabular-nums',
                    isToday && 'bg-primary font-medium text-primary-foreground',
                )}
            >
                {Number(date.slice(8))}
            </time>
        </p>
    );
}

function daysFrom(first: string, last: string): string[] {
    const days = [first];

    while (days[days.length - 1] < last) {
        days.push(daysBefore(days[days.length - 1], -1));
    }

    return days;
}
