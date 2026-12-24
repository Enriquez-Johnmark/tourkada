import { Link, router } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Pagination } from '@/components/pagination';
import { leftText } from '@/components/seats-left';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatPesos, formatTime } from '@/lib/format';
import type { Paginated } from '@/types';

interface Choice {
    id: number;
    title: string;
    departs_on: string;
    departure_time: string;
    time_zone: string;
    price_centavos: number;
    seats_left: number;
}

interface Props {
    departures: Paginated<Choice>;
    from: string;
    today: string;
}

export default function ChooseDeparture({ departures, from, today }: Props) {
    return (
        <PortalLayout title="New booking" back={{ href: '/agent/bookings', label: 'bookings' }}>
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
                            '/agent/bookings/create',
                            { from: event.target.value },
                            { preserveState: true, replace: true },
                        )
                    }
                />
            </Field>
            {departures.data.length === 0 ? (
                <p className="text-muted-foreground">No departures are on sale from this date. Try an earlier one.</p>
            ) : (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Choose a departure</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {departures.data.map((departure) => (
                            <li key={departure.id}>
                                <Link
                                    href={`/agent/departures/${departure.id}/bookings/create`}
                                    className="flex min-h-11 flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3 hover:bg-accent"
                                >
                                    <span>
                                        <span className="block font-medium">{departure.title}</span>
                                        <span className="text-sm text-muted-foreground">
                                            {formatDay(departure.departs_on)},{' '}
                                            {formatTime(departure.departure_time, departure.time_zone)}
                                        </span>
                                    </span>
                                    <span className="text-sm tabular-nums sm:text-right">
                                        {leftText(Math.max(departure.seats_left, 0))}
                                        <span className="block text-muted-foreground">
                                            {formatPesos(departure.price_centavos)} each
                                        </span>
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                    <p className="text-sm text-muted-foreground">Times are Philippine time.</p>
                </section>
            )}
            <Pagination page={departures} />
        </PortalLayout>
    );
}
