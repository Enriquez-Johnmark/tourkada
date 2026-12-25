import { Link } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { ReportPeriod } from '@/components/report-period';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDate, formatDay, formatDays, formatPesos, plural } from '@/lib/format';
import type { Invoice, Paginated } from '@/types';

interface About {
    id: number;
    reference: string;
    lead_guest: string | null;
    /** The name that someone gave for the invoice. */
    billed_to: string | null;
    package: string;
    departs_on: string;
}

type Props = { waiting: number } & (
    | { show: 'missing'; bookings: Paginated<About & { asked_at: string | null; owed_centavos: number }> }
    | {
          show: 'written';
          from: string;
          to: string;
          today: string;
          count: number;
          sum_centavos: number;
          invoices: Paginated<Invoice & { booking: About }>;
      }
);

export default function Index(props: Props) {
    const { show, waiting } = props;

    return (
        <PortalLayout
            title="Invoices"
            actions={
                show === 'written' &&
                props.count > 0 && (
                    <Button variant="outline" asChild>
                        <a href={`/invoices/export?from=${props.from}&to=${props.to}`}>Download for Excel</a>
                    </Button>
                )
            }
        >
            <FilterTabs
                label="Invoices"
                current={show}
                options={[
                    { value: 'missing', label: waiting > 0 ? `To write (${waiting})` : 'To write' },
                    { value: 'written', label: 'Written' },
                ]}
                href={(value) => (value === 'written' ? '/invoices?show=written' : '/invoices')}
            />
            {show === 'missing' ? <Missing {...props} /> : <Written {...props} />}
        </PortalLayout>
    );
}

function Missing({ bookings }: Extract<Props, { show: 'missing' }>) {
    if (bookings.data.length === 0) {
        return (
            <p className="max-w-prose text-muted-foreground">
                Every booking has its invoice. One comes here when its trip leaves, when a guest cancels and owes a fee,
                or when a guest asks for an invoice.
            </p>
        );
    }

    return (
        <>
            <p className="max-w-prose">
                Write each invoice as you always do. Then open the booking, and add the number of the invoice.
            </p>
            <div className="rounded-lg border bg-card">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Write it to</TableHead>
                            <TableHead className="hidden md:table-cell">Trip</TableHead>
                            <TableHead className="text-right">Amount</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {bookings.data.map((booking) => (
                            <TableRow key={booking.id}>
                                <TableCell className="font-medium whitespace-normal">
                                    <Name booking={booking} />
                                    {booking.asked_at && (
                                        <span className="mt-1 block">
                                            <Badge variant="outline">Asked {formatDate(booking.asked_at)}</Badge>
                                        </span>
                                    )}
                                </TableCell>
                                <TableCell className="hidden whitespace-normal md:table-cell">
                                    {booking.package}
                                    <span className="block text-muted-foreground">{formatDay(booking.departs_on)}</span>
                                </TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {formatPesos(booking.owed_centavos)}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
            <Pagination page={bookings} />
        </>
    );
}

function Written({ from, to, today, count, sum_centavos, invoices }: Extract<Props, { show: 'written' }>) {
    return (
        <>
            <ReportPeriod
                key={`${from}${to}`}
                path="/invoices"
                kept={{ show: 'written' }}
                label="Written from"
                from={from}
                to={to}
                today={today}
            />
            <section className="grid gap-3">
                <h2 className="text-lg font-semibold">{formatDays(from, to)}</h2>
                <p>
                    {count > 0
                        ? `${plural(count, 'invoice')}, for ${formatPesos(sum_centavos)} in all.`
                        : 'No invoices with a day in this period.'}
                </p>
                {count > 0 && (
                    <div className="rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Number</TableHead>
                                    <TableHead>Written to</TableHead>
                                    <TableHead className="hidden md:table-cell">Day</TableHead>
                                    <TableHead className="text-right">Amount</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {invoices.data.map(({ booking, ...invoice }) => (
                                    <TableRow key={invoice.id}>
                                        <TableCell className="font-medium whitespace-normal tabular-nums">
                                            {invoice.number}
                                            <span className="block font-normal text-muted-foreground md:hidden">
                                                {formatDay(invoice.issued_on)}
                                            </span>
                                        </TableCell>
                                        <TableCell className="whitespace-normal">
                                            <Name booking={booking} />
                                        </TableCell>
                                        <TableCell className="hidden md:table-cell">
                                            {formatDay(invoice.issued_on)}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {formatPesos(invoice.amount_centavos)}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                )}
            </section>
            <Pagination page={invoices} />
        </>
    );
}

/** Whose name is on it, and which booking it is for. */
function Name({ booking }: { booking: About }) {
    const lead = booking.lead_guest ?? 'No name yet';

    return (
        <>
            <Link href={`/bookings/${booking.id}`} className="underline-offset-4 hover:underline">
                {booking.billed_to ?? lead}
            </Link>
            <span className="block font-normal text-muted-foreground">
                {booking.billed_to && `For ${lead}, `}
                {booking.reference}
            </span>
        </>
    );
}
