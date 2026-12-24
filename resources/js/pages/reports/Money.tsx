import { Link } from '@inertiajs/react';
import { ReportPeriod, ReportTabs } from '@/components/report-period';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDays, formatPrice, plural } from '@/lib/format';

interface Sums {
    received_centavos: number;
    returned_centavos: number;
}

interface Part extends Sums {
    name: string;
    payments: number;
}

interface Owing {
    id: number;
    reference: string;
    lead_guest: string | null;
    package: string;
    departs_on: string;
    due_on: string;
    left_centavos: number;
}

interface Props {
    from: string;
    to: string;
    today: string;
    /** How many days the report covers. */
    days: number;
    sums: Sums;
    /** The same number of days, right before these. */
    before: Sums;
    ways: Part[];
    packages: Part[];
    left_centavos: number;
    /** What gift vouchers paid for bookings on these days. It was counted when they were sold. */
    vouchers_used_centavos: number;
    /** What people can still use, as of today. */
    vouchers_left_centavos: number;
    owing_count: number;
    /** The first of them, by the day the trip leaves. */
    owing: Owing[];
}

const kept = ({ received_centavos, returned_centavos }: Sums) => received_centavos - returned_centavos;

export default function MoneyReport(props: Props) {
    const { from, to, today, days, sums, before, ways, packages, left_centavos, owing_count, owing } = props;
    const { vouchers_used_centavos, vouchers_left_centavos } = props;
    const facts: [string, number, string][] = [
        ['Received', sums.received_centavos, 'From guests on these days'],
        ['Given back', sums.returned_centavos, 'Refunds on these days'],
        ['Kept', kept(sums), `${formatPrice(kept(before))} in the ${plural(days, 'day')} before`],
        ['Still to come', left_centavos, 'For coming trips, as of today'],
    ];

    return (
        <PortalLayout
            title="Reports"
            actions={
                ways.length > 0 && (
                    <Button variant="outline" asChild>
                        <a href={`/reports/money/export?from=${from}&to=${to}`}>Download for Excel</a>
                    </Button>
                )
            }
        >
            <ReportTabs current="/reports/money" from={from} to={to} />
            <ReportPeriod
                key={`${from}${to}`}
                path="/reports/money"
                label="Paid from"
                from={from}
                to={to}
                today={today}
            />
            <section className="grid gap-4">
                <h2 className="text-lg font-semibold">{formatDays(from, to)}</h2>
                <dl className="grid grid-cols-2 gap-x-6 gap-y-4 rounded-lg border bg-card p-4 lg:grid-cols-4">
                    {facts.map(([name, amount, note]) => (
                        <div key={name}>
                            <dt className="text-sm text-muted-foreground">{name}</dt>
                            <dd className="text-xl font-semibold tabular-nums">{formatPrice(amount)}</dd>
                            <dd className="text-sm text-muted-foreground">{note}</dd>
                        </div>
                    ))}
                </dl>
                {ways.length === 0 && <p className="text-muted-foreground">No money came in or went out.</p>}
            </section>
            <Parts title="How it was paid" first="Way" parts={ways} />
            <Parts title="What it was for" first="Package or voucher" parts={packages} />
            {ways.length > 0 && (
                <p className="max-w-prose text-sm text-muted-foreground">
                    This counts what guests paid. An online payment provider takes its fee from that later.
                </p>
            )}
            {(vouchers_used_centavos > 0 || vouchers_left_centavos > 0) && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Gift vouchers</h2>
                    <p className="max-w-prose">
                        Guests paid {formatPrice(vouchers_used_centavos)} with vouchers on these days, and{' '}
                        <Link href="/vouchers" className="font-medium underline underline-offset-4">
                            {formatPrice(vouchers_left_centavos)} is left
                        </Link>{' '}
                        for them to use, as of today. A voucher counts as money on the day you sell it, so what it pays
                        for later isn't counted again.
                    </p>
                </section>
            )}
            {owing.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Who still has to pay</h2>
                    <div className="rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Booking</TableHead>
                                    <TableHead className="hidden md:table-cell">Trip</TableHead>
                                    <TableHead className="hidden md:table-cell">Pay by</TableHead>
                                    <TableHead className="text-right">Left</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {owing.map((row) => (
                                    <TableRow key={row.id}>
                                        <TableCell className="font-medium whitespace-normal">
                                            <Link
                                                href={`/bookings/${row.id}`}
                                                className="underline-offset-4 hover:underline"
                                            >
                                                {row.lead_guest ?? 'No name yet'}
                                            </Link>
                                            <span className="block font-normal text-muted-foreground">
                                                {row.reference}
                                            </span>
                                            <span className="block font-normal text-muted-foreground md:hidden">
                                                {row.package}, {formatDay(row.departs_on)}. Pay by{' '}
                                                {formatDay(row.due_on)}
                                            </span>
                                        </TableCell>
                                        <TableCell className="hidden whitespace-normal md:table-cell">
                                            {row.package}
                                            <span className="block text-muted-foreground">
                                                {formatDay(row.departs_on)}
                                            </span>
                                        </TableCell>
                                        <TableCell className="hidden md:table-cell">
                                            {row.due_on < today ? (
                                                <strong className="font-semibold text-destructive">
                                                    Late since {formatDay(row.due_on)}
                                                </strong>
                                            ) : (
                                                formatDay(row.due_on)
                                            )}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {formatPrice(row.left_centavos)}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <p className="max-w-prose text-sm text-muted-foreground">
                        Confirmed bookings of coming trips, as of today.
                        {owing_count > owing.length &&
                            ` These are the first ${owing.length} of ${owing_count}, by the day the trip leaves.`}
                    </p>
                </section>
            )}
        </PortalLayout>
    );
}

function Parts({ title, first, parts }: { title: string; first: string; parts: Part[] }) {
    return parts.length > 0 ? (
        <section className="grid gap-3">
            <h2 className="font-semibold">{title}</h2>
            <div className="max-w-3xl rounded-lg border bg-card">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>{first}</TableHead>
                            <TableHead className="hidden text-right sm:table-cell">Payments and refunds</TableHead>
                            <TableHead className="text-right">Received</TableHead>
                            <TableHead className="text-right">Given back</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {parts.map((part) => (
                            <TableRow key={part.name}>
                                <TableCell className="whitespace-normal">{part.name}</TableCell>
                                <TableCell className="hidden text-right tabular-nums sm:table-cell">
                                    {part.payments}
                                </TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {formatPrice(part.received_centavos)}
                                </TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {formatPrice(part.returned_centavos)}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
        </section>
    ) : null;
}
