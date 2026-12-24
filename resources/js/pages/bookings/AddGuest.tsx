import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { RateSelect } from '@/components/rate-select';
import { OverCapacityReason, SeatFields, type SeatData } from '@/components/seat-fields';
import { SeatsLeft } from '@/components/seats-left';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, zoneName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Booking, Departure, SeatState, Taken } from '@/types';

interface Props {
    booking: Booking;
    departure: Departure;
    state: SeatState;
    seats: Taken;
    is_open: boolean;
    can_hold: boolean;
}

interface FormData extends SeatData {
    first_name: string;
    last_name: string;
    rate_name: string | null;
}

export default function AddGuest({ booking, departure, state, seats, is_open, can_hold }: Props) {
    const form = useForm<FormData>({
        first_name: '',
        last_name: '',
        rate_name: null,
        status: can_hold && state !== 'confirmed' ? 'held' : 'confirmed',
        hold_until: '',
        over_capacity_reason: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const isFull = seats.confirmed + seats.held >= departure.capacity;

    return (
        <PortalLayout
            title="Add a guest"
            actions={
                <Button variant="outline" asChild>
                    <Link href={`/bookings/${booking.id}`}>Back to {booking.reference}</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3">
                <p>
                    <strong className="font-semibold">{departure.tour_package.title}</strong>
                    <span className="block text-sm text-muted-foreground">
                        {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                        {zoneName(departure.time_zone)}
                    </span>
                </p>
                <SeatsLeft seats={seats} capacity={departure.capacity} />
            </div>
            {!is_open || state === 'cancelled' ? (
                <p>
                    {state === 'cancelled'
                        ? 'This booking is cancelled. Create a new one instead.'
                        : 'This departure takes no more guests.'}
                </p>
            ) : (
                <form
                    className="grid gap-10"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/bookings/${booking.id}/guests`, {
                            preserveScroll: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Section title="Guest">
                        <Pair>
                            <Field
                                id="last_name"
                                label="Last name (optional)"
                                hint="You can add it later. A guest with only one name has it here."
                                error={errors.last_name}
                            >
                                <Input
                                    id="last_name"
                                    maxLength={100}
                                    aria-invalid={errors.last_name ? true : undefined}
                                    value={data.last_name}
                                    onChange={(event) => setData('last_name', event.target.value)}
                                />
                            </Field>
                            <Field id="first_name" label="First name (optional)" error={errors.first_name}>
                                <Input
                                    id="first_name"
                                    maxLength={100}
                                    aria-invalid={errors.first_name ? true : undefined}
                                    value={data.first_name}
                                    onChange={(event) => setData('first_name', event.target.value)}
                                />
                            </Field>
                        </Pair>
                        {departure.busy_from !== null ? (
                            <p className="text-sm">Free. The price is for the whole van.</p>
                        ) : departure.boat_id === null ? (
                            <RateSelect
                                rates={booking.rates}
                                value={data.rate_name}
                                onChange={(name) => setData('rate_name', name)}
                                error={errors.rate_name}
                            />
                        ) : (
                            <p className="text-sm">
                                Free while the price of the boat covers this guest. After that, they pay the price for
                                an extra guest.
                            </p>
                        )}
                    </Section>
                    <Section title="Booking">
                        <SeatFields
                            data={data}
                            onChange={(changes) => setData({ ...data, ...changes })}
                            errors={errors}
                            canHold={can_hold}
                        />
                        <FieldError message={errors.seats} />
                        {(isFull || errors.seats) && (
                            <OverCapacityReason
                                value={data.over_capacity_reason}
                                onChange={(reason) => setData('over_capacity_reason', reason)}
                                error={errors.over_capacity_reason}
                            />
                        )}
                    </Section>
                    <SaveBar
                        label="Add guest"
                        processing={form.processing}
                        error={errors.status ?? (form.hasErrors ? 'Check the marked fields.' : null)}
                    />
                </form>
            )}
        </PortalLayout>
    );
}
