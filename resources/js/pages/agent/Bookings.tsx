import { Link } from '@inertiajs/react';
import { type BookingRow, BookingTable } from '@/components/booking-table';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { Paginated } from '@/types';

export default function Bookings({ bookings, search }: { bookings: Paginated<BookingRow>; search: string }) {
    return (
        <PortalLayout
            title="Bookings"
            actions={
                <Button asChild>
                    <Link href="/agent/bookings/create">New booking</Link>
                </Button>
            }
        >
            <SearchForm href="/agent/bookings" search={search} label="Name, reference, email or phone" />
            {bookings.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {search ? 'No bookings match.' : 'No bookings yet. Create one for your first customer.'}
                </p>
            ) : (
                <BookingTable bookings={bookings.data} base="/agent/bookings" />
            )}
            <Pagination page={bookings} />
        </PortalLayout>
    );
}
