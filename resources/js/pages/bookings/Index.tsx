import { Link } from '@inertiajs/react';
import { type BookingRow, BookingTable } from '@/components/booking-table';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { Paginated, SeatState } from '@/types';

type Show = 'all' | 'requests' | SeatState;

const states = [
    { value: 'all', label: 'All' },
    { value: 'held', label: 'Held' },
    { value: 'confirmed', label: 'Confirmed' },
    { value: 'expired', label: 'Expired' },
    { value: 'cancelled', label: 'Cancelled' },
    { value: 'requests', label: 'Requests' },
];

const emptyText: Record<Show, string> = {
    all: 'No bookings yet. Create one when a guest calls or walks in.',
    held: 'No booking is waiting to be confirmed.',
    confirmed: 'No confirmed bookings yet.',
    expired: 'No hold has run out.',
    cancelled: 'No bookings were cancelled.',
    requests: 'Nobody is waiting for an answer about a cancellation or a discount.',
};

interface Props {
    bookings: Paginated<BookingRow>;
    show: Show;
    search: string;
    /** Bookings with a request that nobody answered yet. */
    waiting: number;
}

export default function Index({ bookings, show, search, waiting }: Props) {
    const tabs = states.map((state) =>
        state.value === 'requests' && waiting > 0 ? { ...state, label: `Requests (${waiting})` } : state,
    );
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
                <FilterTabs label="Bookings to show" current={show} options={tabs} href={address} />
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
                <BookingTable bookings={bookings.data} base="/bookings" />
            )}
            <Pagination page={bookings} />
        </PortalLayout>
    );
}
