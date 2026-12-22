import { Link } from '@inertiajs/react';
import { BookingStatusBadge } from '@/components/booking-status';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime } from '@/lib/format';
import type { Paginated, SeatState } from '@/types';

interface BookingRow {
    id: number;
    reference: string;
    state: SeatState;
    lead_guest: string | null;
    guests: number;
    package: string;
    departs_on: string;
    departure_time: string;
}

type Show = 'all' | SeatState;

const states = [
    { value: 'all', label: 'All' },
    { value: 'held', label: 'Held' },
    { value: 'confirmed', label: 'Confirmed' },
    { value: 'expired', label: 'Expired' },
    { value: 'cancelled', label: 'Cancelled' },
];

const emptyText: Record<Show, string> = {
    all: 'No bookings yet. Create one when a guest calls or walks in.',
    held: 'No booking is waiting to be confirmed.',
    confirmed: 'No confirmed bookings yet.',
    expired: 'No hold has run out.',
    cancelled: 'No bookings were cancelled.',
};

interface Props {
    bookings: Paginated<BookingRow>;
    show: Show;
    search: string;
}

export default function Index({ bookings, show, search }: Props) {
    const address = (value: string | null) => {
        const query = new URLSearchParams();

        if (value && value !== 'all') {
            query.set('show', value);
        }

        if (search) {
            query.set('search', search);
        }

        return query.size > 0 ? `/bookings?${query}` : '/bookings';
    };

    return (
        <PortalLayout
            title="Bookings"
            actions={
                <Button asChild>
                    <Link href="/bookings/create">New booking</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs label="Bookings to show" current={show} options={states} href={address} />
                <SearchForm
                    href="/bookings"
                    search={search}
                    label="Name, reference, email or phone"
                    filters={show === 'all' ? undefined : { show }}
                />
            </div>
            {bookings.data.length === 0 ? (
                <p className="text-muted-foreground">{search ? 'No bookings match.' : emptyText[show]}</p>
            ) : (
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
                                {bookings.data.map((booking) => (
                                    <TableRow key={booking.id}>
                                        <TableCell className="whitespace-normal">
                                            <Link
                                                href={`/bookings/${booking.id}`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {booking.lead_guest ?? 'No name yet'}
                                            </Link>
                                            <p className="text-muted-foreground tabular-nums">{booking.reference}</p>
                                            <p className="text-muted-foreground sm:hidden">
                                                {booking.package}, {formatDay(booking.departs_on)}
                                            </p>
                                        </TableCell>
                                        <TableCell className="hidden whitespace-normal sm:table-cell">
                                            {booking.package}
                                            <p className="text-muted-foreground">
                                                {formatDay(booking.departs_on)}, {formatTime(booking.departure_time)}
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
            )}
            <Pagination page={bookings} />
        </PortalLayout>
    );
}
