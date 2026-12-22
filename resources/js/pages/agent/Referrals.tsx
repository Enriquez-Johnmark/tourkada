import { Link } from '@inertiajs/react';
import { BookingStatusBadge } from '@/components/booking-status';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDiscount, plural } from '@/lib/format';
import type { Discount, Paginated, SeatState } from '@/types';

interface Code {
    code: string;
    is_active: boolean;
    /** What it gives today. */
    discount: Discount | null;
    ends_on: string | null;
}

interface Referral {
    id: number;
    /** Only for a booking the agent made. */
    own_reference: string | null;
    code: string | null;
    title: string;
    departs_on: string;
    guests: number;
    state: SeatState;
    points: number | null;
}

interface Props {
    codes: Code[];
    points: number;
    referrals: Paginated<Referral>;
}

export default function Referrals({ codes, points, referrals }: Props) {
    return (
        <PortalLayout title="Referrals">
            <section className="grid gap-1">
                <p className="text-xl font-semibold tabular-nums">{plural(points, 'point')}</p>
                <p className="max-w-prose text-sm text-muted-foreground">
                    You get 1 point for every ₱100 paid by guests who travelled. Points arrive when the company
                    completes the trip.
                </p>
            </section>
            {codes.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Your codes</h2>
                    <ul className="max-w-xl divide-y rounded-lg border bg-card text-sm">
                        {codes.map((code) => (
                            <li
                                key={code.code}
                                className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3"
                            >
                                <span className="font-medium">{code.code}</span>
                                {code.is_active ? (
                                    <span className="text-muted-foreground">
                                        {code.discount
                                            ? `${formatDiscount(code.discount)}${code.ends_on ? ` until ${formatDay(code.ends_on)}` : ''}`
                                            : 'No discount today'}
                                    </span>
                                ) : (
                                    <Badge variant="secondary">Off</Badge>
                                )}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            <section className="grid gap-3">
                <h2 className="font-semibold">Customers you sent</h2>
                {referrals.data.length === 0 ? (
                    <p className="text-muted-foreground">
                        Nobody yet. Your own bookings and bookings with your code show here.
                    </p>
                ) : (
                    <div className="rounded-lg border bg-card">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Trip</TableHead>
                                    <TableHead>From</TableHead>
                                    <TableHead className="text-right">Points</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {referrals.data.map((referral) => (
                                    <TableRow key={referral.id}>
                                        <TableCell className="whitespace-normal">
                                            <span className="font-medium">{referral.title}</span>
                                            <p className="text-muted-foreground">
                                                {formatDay(referral.departs_on)}
                                                {referral.guests > 0 && `, ${plural(referral.guests, 'guest')}`}{' '}
                                                <BookingStatusBadge state={referral.state} />
                                            </p>
                                        </TableCell>
                                        <TableCell className="whitespace-normal">
                                            {referral.own_reference && (
                                                <Link
                                                    href={`/agent/bookings/${referral.id}`}
                                                    className="underline underline-offset-4"
                                                >
                                                    {referral.own_reference}
                                                </Link>
                                            )}
                                            {referral.code && (
                                                <p className="text-muted-foreground">Code {referral.code}</p>
                                            )}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {referral.points ?? (referral.state === 'cancelled' ? 'None' : 'Not yet')}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                )}
                <Pagination page={referrals} />
            </section>
        </PortalLayout>
    );
}
