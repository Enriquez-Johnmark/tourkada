import { Link, router } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Pagination } from '@/components/pagination';
import { leftText } from '@/components/seats-left';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime } from '@/lib/format';
import type { Departure, Paginated, ReturningCustomer, Taken } from '@/types';

interface Props {
    departures: Paginated<Departure>;
    seats: Record<string, Taken>;
    from: string;
    today: string;
    customer: ReturningCustomer | null;
}

export default function Create({ departures, seats, from, today, customer }: Props) {
    return (
        <PortalLayout
            title={customer ? `New booking for ${customer.name}` : 'New booking'}
            back={{ href: '/bookings', label: 'bookings' }}
        >
            <Field id="from" label="Leaving on or after">
                <Input
                    id="from"
                    type="date"
                    className="sm:max-w-48"
                    min={today}
                    value={from}
                    onChange={(event) =>
                        event.target.value &&
                        router.get(
                            '/bookings/create',
                            { from: event.target.value, ...(customer && { customer: customer.id }) },
                            { preserveState: true, replace: true },
                        )
                    }
                />
            </Field>
            {departures.data.length === 0 ? (
                <p className="text-muted-foreground">
                    No departures are on sale from this date.{' '}
                    <Link href="/departures" className="text-foreground underline underline-offset-4">
                        See all departures
                    </Link>
                </p>
            ) : (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Choose a departure</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {departures.data.map((departure) => {
                            const taken = seats[departure.id];
                            const left = departure.capacity - (taken?.confirmed ?? 0) - (taken?.held ?? 0);

                            return (
                                <li key={departure.id}>
                                    <Link
                                        href={`/departures/${departure.id}/bookings/create${customer ? `?customer=${customer.id}` : ''}`}
                                        className="flex min-h-11 flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3 hover:bg-accent"
                                    >
                                        <span>
                                            <span className="block font-medium">{departure.tour_package.title}</span>
                                            <span className="text-sm text-muted-foreground">
                                                {formatDay(departure.departs_on)},{' '}
                                                {formatTime(departure.departure_time, departure.time_zone)}
                                            </span>
                                        </span>
                                        <span className={left <= 0 ? 'text-sm font-medium' : 'text-sm tabular-nums'}>
                                            {leftText(left)}
                                        </span>
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                    <p className="text-sm text-muted-foreground">Times are Philippine time.</p>
                </section>
            )}
            <Pagination page={departures} />
        </PortalLayout>
    );
}
