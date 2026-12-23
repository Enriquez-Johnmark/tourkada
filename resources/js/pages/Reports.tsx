import { Link, useForm } from '@inertiajs/react';
import { DepartureStatusBadge } from '@/components/departure-status';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDays, formatPrice, plural, sourceNames } from '@/lib/format';
import type { BookingSource, DepartureStatus, Money } from '@/types';

interface Row {
    id: number;
    title: string;
    departs_on: string;
    status: DepartureStatus;
    capacity: number;
    confirmed: number;
    held: number;
    cancelled: number;
    arrived: number;
    no_shows: number;
    money: Money;
}

interface Props {
    from: string;
    to: string;
    today: string;
    totals: Omit<Row, 'id' | 'title' | 'departs_on' | 'status' | 'arrived' | 'money'> & {
        departures: number;
        called_off: number;
    };
    /** Of every departure, also those called off. */
    money: Money;
    /** What visitors did on the booking site on these days. */
    visits: { title: string; opened: number; started: number; booked: number }[];
    sources: { source: BookingSource; bookings: number; guests: number }[];
    agents: { name: string; bookings: number; guests: number; points: number }[];
    departures: Row[];
}

export default function Reports({ from, to, today, totals, money, visits, sources, agents, departures }: Props) {
    const filled = totals.capacity === 0 ? 0 : Math.round((totals.confirmed / totals.capacity) * 100);
    const facts: [string, string, string][] = [
        [
            'Departures',
            String(totals.departures),
            totals.called_off > 0 ? `${totals.called_off} more called off or moved` : 'None called off',
        ],
        ['Seats filled', `${filled}%`, `${totals.confirmed} confirmed of ${totals.capacity}`],
        ['Seats on hold', String(totals.held), 'Not confirmed yet'],
        ['Cancelled guests', String(totals.cancelled), plural(totals.no_shows, 'no-show')],
    ];
    const uncounted = departures.filter((row) => row.money.costs_centavos === 0).length;

    return (
        <PortalLayout
            title="Reports"
            actions={
                departures.length > 0 && (
                    <Button variant="outline" asChild>
                        <a href={`/reports/export?from=${from}&to=${to}`}>Download for Excel</a>
                    </Button>
                )
            }
        >
            <Period key={`${from}${to}`} from={from} to={to} today={today} />
            <section className="grid gap-4">
                <h2 className="text-lg font-semibold">{formatDays(from, to)}</h2>
                {departures.length === 0 ? (
                    <p className="text-muted-foreground">No departures were on sale for these days.</p>
                ) : (
                    <dl className="grid grid-cols-2 gap-x-6 gap-y-4 rounded-lg border bg-card p-4 lg:grid-cols-4">
                        {facts.map(([name, value, note]) => (
                            <div key={name}>
                                <dt className="text-sm text-muted-foreground">{name}</dt>
                                <dd className="text-xl font-semibold tabular-nums">{value}</dd>
                                <dd className="text-sm text-muted-foreground">{note}</dd>
                            </div>
                        ))}
                    </dl>
                )}
            </section>
            {departures.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Profit</h2>
                    <dl className="grid max-w-xl gap-2 rounded-lg border bg-card p-4 text-sm tabular-nums">
                        <div className="flex justify-between gap-4">
                            <dt>What guests owe</dt>
                            <dd>{formatPrice(money.owed_centavos)}</dd>
                        </div>
                        <div className="flex justify-between gap-4">
                            <dt>Costs</dt>
                            <dd>{formatPrice(money.costs_centavos)}</dd>
                        </div>
                        <div className="flex justify-between gap-4 border-t pt-2 text-base font-semibold">
                            <dt>{money.profit_centavos < 0 ? 'Loss' : 'Profit'}</dt>
                            <dd>{formatPrice(Math.abs(money.profit_centavos))}</dd>
                        </div>
                    </dl>
                    <p className="max-w-prose text-sm text-muted-foreground">
                        This counts every departure below, also those called off. It doesn't say who has paid.
                        {uncounted > 0 && ` ${plural(uncounted, 'departure')} still without costs.`}
                    </p>
                </section>
            )}
            {departures.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Each departure</h2>
                    <div className="rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Departure</TableHead>
                                    <TableHead className="text-right">Confirmed</TableHead>
                                    <TableHead className="hidden text-right md:table-cell">Held</TableHead>
                                    <TableHead className="hidden text-right md:table-cell">Cancelled</TableHead>
                                    <TableHead className="hidden text-right md:table-cell">Arrived</TableHead>
                                    <TableHead className="hidden text-right md:table-cell">No-shows</TableHead>
                                    <TableHead className="hidden text-right md:table-cell">Profit</TableHead>
                                    <TableHead className="hidden md:table-cell">Status</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {departures.map((row) => (
                                    <TableRow key={row.id}>
                                        <TableCell className="font-medium whitespace-normal">
                                            <Link
                                                href={`/departures/${row.id}/edit`}
                                                className="underline-offset-4 hover:underline"
                                            >
                                                {row.title}
                                            </Link>
                                            <span className="block font-normal text-muted-foreground">
                                                {formatDay(row.departs_on)}
                                            </span>
                                            <span className="mt-1 grid justify-items-start gap-1 font-normal text-muted-foreground md:hidden">
                                                {row.held} held, {row.cancelled} cancelled, {row.arrived} arrived,{' '}
                                                {plural(row.no_shows, 'no-show')}
                                                {row.money.costs_centavos > 0 &&
                                                    `. Profit ${formatPrice(row.money.profit_centavos)}`}
                                                <DepartureStatusBadge status={row.status} />
                                            </span>
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {row.confirmed} of {row.capacity}
                                        </TableCell>
                                        <TableCell className="hidden text-right tabular-nums md:table-cell">
                                            {row.held}
                                        </TableCell>
                                        <TableCell className="hidden text-right tabular-nums md:table-cell">
                                            {row.cancelled}
                                        </TableCell>
                                        <TableCell className="hidden text-right tabular-nums md:table-cell">
                                            {row.arrived}
                                        </TableCell>
                                        <TableCell className="hidden text-right tabular-nums md:table-cell">
                                            {row.no_shows}
                                        </TableCell>
                                        <TableCell className="hidden text-right tabular-nums md:table-cell">
                                            <Link
                                                href={`/departures/${row.id}/costs`}
                                                className="underline-offset-4 hover:underline"
                                            >
                                                {row.money.costs_centavos === 0
                                                    ? 'Add costs'
                                                    : formatPrice(row.money.profit_centavos)}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="hidden md:table-cell">
                                            <DepartureStatusBadge status={row.status} />
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <p className="text-sm text-muted-foreground">
                        The totals above leave out departures that were called off or moved.
                    </p>
                </section>
            )}
            {visits.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">On your booking site in these days</h2>
                    <div className="max-w-3xl rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Package</TableHead>
                                    <TableHead className="text-right">Opened</TableHead>
                                    <TableHead className="text-right">Started</TableHead>
                                    <TableHead className="text-right">Booked</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {visits.map((row) => (
                                    <TableRow key={row.title}>
                                        <TableCell className="whitespace-normal">{row.title}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.opened}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.started}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.booked}</TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <p className="max-w-prose text-sm text-muted-foreground">
                        How often a trip's page was opened, its booking form was opened, and a booking was sent. We
                        count pages and not people, so the same person can count twice. Nothing about them is kept.
                    </p>
                </section>
            )}
            {sources.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Where confirmed bookings came from</h2>
                    <div className="max-w-xl rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Source</TableHead>
                                    <TableHead className="text-right">Bookings</TableHead>
                                    <TableHead className="text-right">Guests</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {sources.map((row) => (
                                    <TableRow key={row.source}>
                                        <TableCell>{sourceNames[row.source]}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.bookings}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.guests}</TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                </section>
            )}
            {agents.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">What agents brought</h2>
                    <div className="max-w-xl rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Agent</TableHead>
                                    <TableHead className="text-right">Bookings</TableHead>
                                    <TableHead className="text-right">Guests</TableHead>
                                    <TableHead className="text-right">Points</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {agents.map((row) => (
                                    <TableRow key={row.name}>
                                        <TableCell className="whitespace-normal">{row.name}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.bookings}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.guests}</TableCell>
                                        <TableCell className="text-right tabular-nums">{row.points}</TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <p className="text-sm text-muted-foreground">
                        Agents get their points when a Manager completes the departure.
                    </p>
                </section>
            )}
        </PortalLayout>
    );
}

function Period({ from, to, today }: Pick<Props, 'from' | 'to' | 'today'>) {
    const form = useForm({ from, to });
    const year = today.slice(0, 4);

    return (
        <form
            className="flex flex-wrap items-end gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                form.get('/reports');
            }}
        >
            <div className="grid gap-2">
                <Label htmlFor="from">Leaving from</Label>
                <Input
                    id="from"
                    type="date"
                    required
                    value={form.data.from}
                    onChange={(event) => form.setData('from', event.target.value)}
                />
            </div>
            <div className="grid gap-2">
                <Label htmlFor="to">Until</Label>
                <Input
                    id="to"
                    type="date"
                    required
                    value={form.data.to}
                    onChange={(event) => form.setData('to', event.target.value)}
                />
            </div>
            <Button type="submit" variant="outline">
                Show
            </Button>
            <Button variant="ghost" asChild>
                <Link href="/reports">This month</Link>
            </Button>
            <Button variant="ghost" asChild>
                <Link href={`/reports?from=${year}-01-01&to=${year}-12-31`}>This year</Link>
            </Button>
        </form>
    );
}
