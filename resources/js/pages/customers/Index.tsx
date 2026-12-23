import { Link } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, plural } from '@/lib/format';
import type { Paginated } from '@/types';

export interface Customer {
    id: number;
    name: string | null;
    email: string | null;
    contact_number: string | null;
    whatsapp_number: string | null;
    nationality: string | null;
}

export interface Trips {
    bookings: number;
    /** Trips that ran with them. */
    travelled: number;
    last_on: string | null;
    next_on: string | null;
}

interface Props {
    customers: Paginated<Customer & { trips: Trips }>;
    search: string;
}

export default function Index({ customers, search }: Props) {
    return (
        <PortalLayout title="Customers">
            <p className="max-w-prose text-muted-foreground">
                Everyone who booked, whether here, on your site or with an agent.
            </p>
            <SearchForm href="/customers" search={search} label="Name, email or number" />
            {customers.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {search ? `Nobody fits “${search}”.` : 'Nobody has booked yet.'}
                </p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {customers.data.map(({ id, name, email, contact_number, trips }) => (
                        <li key={id}>
                            <Link
                                href={`/customers/${id}`}
                                className="flex min-h-14 flex-wrap items-center justify-between gap-x-6 gap-y-1 px-4 py-3 hover:bg-accent focus-visible:-outline-offset-2"
                            >
                                <span className="min-w-0">
                                    <span className="block font-medium break-words">{name ?? 'No name yet'}</span>
                                    <span className="block text-sm break-words text-muted-foreground">
                                        {[email, contact_number].filter(Boolean).join(', ')}
                                    </span>
                                </span>
                                <span className="text-sm sm:text-right">
                                    <span className="block tabular-nums">{plural(trips.bookings, 'booking')}</span>
                                    <TripDays trips={trips} />
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
            <Pagination page={customers} />
        </PortalLayout>
    );
}

/** When they travel next, or when they last did. */
export function TripDays({ trips: { next_on, last_on } }: { trips: Trips }) {
    if (next_on) {
        return <span className="block">Travels {formatDay(next_on)}</span>;
    }

    return (
        <span className="block text-muted-foreground">
            {last_on ? `Travelled ${formatDay(last_on)}` : 'No trip yet'}
        </span>
    );
}
