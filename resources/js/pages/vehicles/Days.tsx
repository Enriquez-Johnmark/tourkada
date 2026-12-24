import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDays, formatTime, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Vehicle } from '@/types';

interface Trip {
    id: number;
    title: string;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
    /** A ride keeps its van for some hours, and any other trip for whole days. */
    is_ride: boolean;
    /** One group has the boat to itself. */
    is_whole: boolean;
    guests: number;
}

interface Closure {
    id: number;
    starts_on: string;
    ends_on: string;
    reason: string | null;
}

interface Props {
    vehicle: Vehicle;
    today: string;
    /** The trips that use it. */
    busy: Trip[];
    closures: Closure[];
    /** What a group can book on it. */
    trips: { id: number; title: string }[];
}

export default function Days({ vehicle, today, busy, closures, trips }: Props) {
    const isBoat = vehicle.kind === 'boat';

    return (
        <PortalLayout
            title={`Days of ${vehicle.name}`}
            actions={
                <>
                    <Button variant="outline" asChild>
                        {isBoat ? (
                            <Link href={`/vehicles/${vehicle.id}/offer`}>Whole boat</Link>
                        ) : (
                            <Link href="/rides">Private vans</Link>
                        )}
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/vehicles">Back to vans and boats</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose text-muted-foreground">
                {isBoat
                    ? "A group can book this boat on every day that has no trip and isn't closed. A shared trip keeps the boat too, as soon as you choose the boat on its departure."
                    : 'A ride keeps this van until it is back and rested, and a shared trip keeps it for the whole day. Guests can book it at any other time, except on closed days.'}
            </p>
            <Section title="Trips ahead">
                {busy.length === 0 ? (
                    <p>Nothing uses it yet.</p>
                ) : (
                    <ul className="divide-y rounded-lg border bg-card">
                        {busy.map((trip) => (
                            <li key={trip.id} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
                                <Link
                                    href={`/departures/${trip.id}/edit`}
                                    className="font-medium underline-offset-4 hover:underline"
                                >
                                    {formatDays(trip.departs_on, trip.last_day)}
                                </Link>
                                <span className="min-w-0 break-words">
                                    {trip.is_ride && `${formatTime(trip.departure_time, trip.time_zone)}, `}
                                    {trip.title}
                                </span>
                                <span className="text-sm text-muted-foreground tabular-nums sm:ml-auto">
                                    {plural(trip.guests, 'guest')}
                                </span>
                                <Badge variant={trip.is_whole ? 'default' : 'outline'}>
                                    {trip.is_ride ? 'Private van' : trip.is_whole ? 'Whole boat' : 'Shared trip'}
                                </Badge>
                            </li>
                        ))}
                    </ul>
                )}
            </Section>
            {isBoat && <PhoneBooking vehicle={vehicle} today={today} trips={trips} />}
            <Section title="Closed days">
                {closures.length > 0 && (
                    <ul className="divide-y rounded-lg border bg-card">
                        {closures.map(({ id, starts_on, ends_on, reason }) => (
                            <li
                                key={id}
                                className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3"
                            >
                                <p className="min-w-0 break-words">
                                    <span className="font-medium">{formatDays(starts_on, ends_on)}</span>
                                    {reason && <span className="block text-sm text-muted-foreground">{reason}</span>}
                                </p>
                                <ConfirmButton
                                    label="Open again"
                                    title={`Open ${formatDays(starts_on, ends_on)} again?`}
                                    description="Guests can book it on these days again."
                                    href={`/boat-closures/${id}`}
                                    method="delete"
                                />
                            </li>
                        ))}
                    </ul>
                )}
                <NewClosure vehicle={vehicle} today={today} />
            </Section>
        </PortalLayout>
    );
}

function PhoneBooking({ vehicle, today, trips }: Pick<Props, 'vehicle' | 'today' | 'trips'>) {
    const form = useForm({ tour_package_id: trips.length === 1 ? String(trips[0].id) : '', day: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <Section title="Book it for a group">
            {trips.length === 0 ? (
                <p>
                    <Link href={`/vehicles/${vehicle.id}/offer`} className="underline underline-offset-4">
                        Put the boat on your site
                    </Link>{' '}
                    first, with a published trip and its price.
                </p>
            ) : (
                <form
                    className="grid gap-5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/vehicles/${vehicle.id}/departures`, { onError: focusFirstError });
                    }}
                >
                    <Pair>
                        <Field id="tour_package_id" label="Trip" error={errors.tour_package_id}>
                            <Select value={data.tour_package_id} onValueChange={(id) => setData('tour_package_id', id)}>
                                <SelectTrigger
                                    id="tour_package_id"
                                    className="w-full"
                                    aria-invalid={errors.tour_package_id ? true : undefined}
                                >
                                    <SelectValue placeholder="Choose one" />
                                </SelectTrigger>
                                <SelectContent>
                                    {trips.map(({ id, title }) => (
                                        <SelectItem key={id} value={String(id)}>
                                            {title}
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </Field>
                        <Field id="day" label="Day it leaves" error={errors.day}>
                            <Input
                                id="day"
                                type="date"
                                required
                                min={today}
                                aria-invalid={errors.day ? true : undefined}
                                value={data.day}
                                onChange={(event) => setData('day', event.target.value)}
                            />
                        </Field>
                    </Pair>
                    <FieldError message={errors.status} />
                    <div className="grid gap-2">
                        <Button type="submit" className="w-fit" disabled={form.processing}>
                            Go on to the guests
                        </Button>
                        <p className="text-sm text-muted-foreground">
                            The boat is theirs once you save the booking on the next page.
                        </p>
                    </div>
                </form>
            )}
        </Section>
    );
}

function NewClosure({ vehicle, today }: Pick<Props, 'vehicle' | 'today'>) {
    const form = useForm({ starts_on: '', ends_on: '', reason: '' });
    const { data, setData, errors } = form;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/vehicles/${vehicle.id}/closures`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => form.reset(),
                });
            }}
        >
            <Pair>
                <Field id="starts_on" label="First day" error={errors.starts_on}>
                    <Input
                        id="starts_on"
                        type="date"
                        required
                        min={today}
                        aria-invalid={errors.starts_on ? true : undefined}
                        value={data.starts_on}
                        onChange={(event) =>
                            setData({
                                ...data,
                                starts_on: event.target.value,
                                ends_on: data.ends_on < event.target.value ? event.target.value : data.ends_on,
                            })
                        }
                    />
                </Field>
                <Field id="ends_on" label="Last day" error={errors.ends_on}>
                    <Input
                        id="ends_on"
                        type="date"
                        required
                        min={data.starts_on || today}
                        aria-invalid={errors.ends_on ? true : undefined}
                        value={data.ends_on}
                        onChange={(event) => setData('ends_on', event.target.value)}
                    />
                </Field>
            </Pair>
            <Field
                id="reason"
                label="Reason (optional)"
                hint="Only your team sees it, such as repairs."
                error={errors.reason}
            >
                <Input
                    id="reason"
                    maxLength={200}
                    aria-invalid={errors.reason ? true : undefined}
                    value={data.reason}
                    onChange={(event) => setData('reason', event.target.value)}
                />
            </Field>
            <div>
                <Button type="submit" variant="outline" disabled={form.processing}>
                    Close these days
                </Button>
            </div>
        </form>
    );
}
