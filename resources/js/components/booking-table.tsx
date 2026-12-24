import { Link } from '@inertiajs/react';
import { BookingStatusBadge } from '@/components/booking-status';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatDay, formatTime } from '@/lib/format';
import type { SeatState } from '@/types';

export interface BookingRow {
    id: number;
    reference: string;
    state: SeatState;
    lead_guest: string | null;
    guests: number;
    package: string;
    departs_on: string;
    departure_time: string;
    time_zone: string;
    /** Who brought it. Agents only see their own, so their list leaves it out. */
    agent?: string | null;
}

/** `base` is where these bookings open: Managers and agents have pages of their own. */
export function BookingTable({ bookings, base }: { bookings: BookingRow[]; base: string }) {
    return (
        <>
            <div className="rounded-lg border bg-card">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Booking</TableHead>
                            <TableHead className="hidden sm:table-cell">Departure</TableHead>
                            <TableHead className="text-right">Guests</TableHead>
                            <TableHead>Status</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {bookings.map((booking) => (
                            <TableRow key={booking.id}>
                                <TableCell className="whitespace-normal">
                                    <Link
                                        href={`${base}/${booking.id}`}
                                        className="font-medium underline-offset-4 hover:underline"
                                    >
                                        {booking.lead_guest ?? 'No name yet'}
                                    </Link>
                                    <p className="text-muted-foreground tabular-nums">{booking.reference}</p>
                                    {booking.agent && <p className="text-muted-foreground">Agent: {booking.agent}</p>}
                                    <p className="text-muted-foreground sm:hidden">
                                        {booking.package}, {formatDay(booking.departs_on)}
                                    </p>
                                </TableCell>
                                <TableCell className="hidden whitespace-normal sm:table-cell">
                                    {booking.package}
                                    <p className="text-muted-foreground">
                                        {formatDay(booking.departs_on)},{' '}
                                        {formatTime(booking.departure_time, booking.time_zone)}
                                    </p>
                                </TableCell>
                                <TableCell className="text-right tabular-nums">{booking.guests}</TableCell>
                                <TableCell>
                                    <BookingStatusBadge state={booking.state} />
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
            <p className="text-sm text-muted-foreground">Times are Philippine time.</p>
        </>
    );
}
