import { Link } from '@inertiajs/react';
import { BookingTable, type BookingRow } from '@/components/booking-table';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { countryName, plural, telLink } from '@/lib/format';
import type { Paginated } from '@/types';
import { type Customer, TripDays, type Trips } from './Index';

interface Props {
    customer: Customer;
    trips: Trips;
    bookings: Paginated<BookingRow>;
}

export default function Show({ customer, trips, bookings }: Props) {
    const { id, name, email, contact_number, whatsapp_number, nationality } = customer;

    return (
        <PortalLayout
            title={name ?? 'No name yet'}
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href="/customers">All customers</Link>
                    </Button>
                    <Button asChild>
                        <Link href={`/bookings/create?customer=${id}`}>New booking</Link>
                    </Button>
                </>
            }
        >
            <dl className="grid gap-x-6 gap-y-3 sm:grid-cols-[10rem_1fr]">
                {email && (
                    <Detail label="Email">
                        <a href={`mailto:${email}`} className="break-all underline underline-offset-4">
                            {email}
                        </a>
                    </Detail>
                )}
                {contact_number && (
                    <Detail label="Contact number">
                        <a href={telLink(contact_number)} className="underline underline-offset-4">
                            {contact_number}
                        </a>
                    </Detail>
                )}
                {whatsapp_number && <Detail label="WhatsApp">{whatsapp_number}</Detail>}
                {nationality && <Detail label="Nationality">{countryName(nationality)}</Detail>}
                <Detail label="Trips">
                    {trips.travelled > 0 && `${plural(trips.travelled, 'trip')} so far. `}
                    <TripDays trips={trips} />
                </Detail>
            </dl>
            <section className="grid gap-3">
                <h2 className="font-semibold">Bookings</h2>
                <BookingTable bookings={bookings.data} base="/bookings" />
                <Pagination page={bookings} />
            </section>
        </PortalLayout>
    );
}

function Detail({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="grid gap-x-6 sm:col-span-2 sm:grid-cols-subgrid">
            <dt className="text-muted-foreground">{label}</dt>
            <dd>{children}</dd>
        </div>
    );
}
