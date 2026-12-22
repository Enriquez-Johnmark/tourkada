import { Link, useForm, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { type BookingGuest, BookingGuests } from '@/components/booking-guests';
import { BookingStatusBadge } from '@/components/booking-status';
import { CancelButton, type CancellationFees } from '@/components/cancel-button';
import { actionNames, Changes, type Fields } from '@/components/changes';
import { FeeList } from '@/components/fee-table';
import { Field, FieldError } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { SeatDialog } from '@/components/seat-dialog';
import { SeatsLeft } from '@/components/seats-left';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos, formatTime, plural, sourceNames } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Booking, BookingSource, Departure, SeatState, SharedProps, Taken } from '@/types';

interface Entry {
    id: number;
    actor_name: string | null;
    action: string;
    before: Fields | null;
    after: Fields | null;
    created_at: string;
}

interface Props extends CancellationFees {
    booking: Booking;
    departure: Departure;
    guests: BookingGuest[];
    state: SeatState;
    seats: Taken;
    is_open: boolean;
    can_hold: boolean;
    cutoff: string;
    history: Entry[];
}

export default function Show({
    booking,
    departure,
    guests,
    state,
    seats,
    is_open,
    can_hold,
    cutoff,
    history,
    fees,
    today,
    booked_on,
}: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const staying = guests.filter((guest) => guest.state !== 'cancelled');
    const expired = staying.filter((guest) => guest.state === 'expired').length;
    const isWaiting = staying.some((guest) => guest.state !== 'confirmed');
    const isFinal = ['completed', 'cancelled', 'moved'].includes(departure.status);
    const total = staying.reduce((sum, guest) => sum + guest.price_centavos, 0);
    const dialog = {
        booking,
        needsSeats: expired,
        seatsLeft: departure.capacity - seats.confirmed - seats.held,
    };

    return (
        <PortalLayout
            title={`Booking ${booking.reference}`}
            actions={
                <>
                    <BookingStatusBadge state={state} />
                    {is_open && isWaiting && (
                        <>
                            <SeatDialog action="confirm" {...dialog} />
                            {can_hold && <SeatDialog action="hold" {...dialog} />}
                        </>
                    )}
                    {!isFinal && state !== 'cancelled' && (
                        <CancelButton
                            label="Cancel booking"
                            title={`Cancel booking ${booking.reference}?`}
                            description={`${plural(staying.length, 'seat is', 'seats are')} free at once. This can't be undone.`}
                            keep="Keep booking"
                            guestIds={staying.map((guest) => guest.id)}
                            fees={fees}
                            today={today}
                            booked_on={booked_on}
                            href={`/bookings/${booking.id}/cancellation`}
                        />
                    )}
                </>
            }
        >
            <FieldError message={errors.status} />
            {departure.status === 'cancelled' && (
                <Notice>This departure was cancelled. Reason: {departure.cancellation_reason}</Notice>
            )}
            {expired > 0 && is_open && (
                <Notice>
                    The hold on {plural(expired, 'seat')} ran out, so anyone can take {expired === 1 ? 'it' : 'them'}{' '}
                    now.{' '}
                    {can_hold
                        ? 'To keep this booking, confirm it or set a new deadline.'
                        : 'To keep this booking, confirm it.'}
                </Notice>
            )}
            {booking.over_capacity_reason && (
                <Notice>Went over capacity. Reason: {booking.over_capacity_reason}</Notice>
            )}
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3">
                <p>
                    <Link
                        href={`/departures/${departure.id}/edit`}
                        className="font-semibold underline-offset-4 hover:underline"
                    >
                        {departure.tour_package.title}
                    </Link>
                    <span className="block text-sm text-muted-foreground">
                        {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)} Philippine time.
                        Booking cutoff {formatDateTime(cutoff)}
                    </span>
                </p>
                <SeatsLeft seats={seats} capacity={departure.capacity} />
            </div>
            <section className="grid gap-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="font-semibold tabular-nums">
                        {plural(staying.length, 'guest')}, {formatPesos(total)}
                    </h2>
                    {is_open && state !== 'cancelled' && (
                        <Button variant="outline" asChild>
                            <Link href={`/bookings/${booking.id}/guests/create`}>Add a guest</Link>
                        </Button>
                    )}
                </div>
                <BookingGuests
                    bookingId={booking.id}
                    guests={guests}
                    isFinal={isFinal}
                    cancellation={{ fees, today, booked_on }}
                />
            </section>
            <BookingDetails booking={booking} />
            <Section title="Sold with">
                <div className="grid gap-2">
                    <h3 className="text-sm font-medium">Cancellation fees</h3>
                    <FeeList steps={booking.cancellation_fees} />
                    {booking.non_refundable_centavos > 0 && (
                        <p className="text-sm text-muted-foreground">
                            At least {formatPesos(booking.non_refundable_centavos)} for each guest.
                        </p>
                    )}
                </div>
                <Terms title="Booking terms" text={booking.booking_terms} />
                <Terms title="Cancellation policy" text={booking.cancellation_policy} />
            </Section>
            <section className="grid gap-3">
                <h2 className="font-semibold">History</h2>
                {history.length > 0 && (
                    <ol className="divide-y rounded-lg border bg-card">
                        {history.map((entry) => (
                            <li key={entry.id} className="grid gap-2 px-4 py-3">
                                <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-sm">
                                    <p>
                                        <strong className="font-medium">{entry.actor_name ?? 'The server'}</strong>{' '}
                                        {actionNames[entry.action] ?? entry.action} this booking
                                    </p>
                                    <p className="text-xs text-muted-foreground tabular-nums">
                                        {formatDateTime(entry.created_at)}
                                    </p>
                                </div>
                                <Changes before={entry.before} after={entry.after} />
                            </li>
                        ))}
                    </ol>
                )}
                <p className="text-sm text-muted-foreground">
                    Times are Philippine time. Personal details that changed are named here, never shown.
                </p>
            </section>
        </PortalLayout>
    );
}

function BookingDetails({ booking }: { booking: Booking }) {
    const form = useForm({
        source: booking.source,
        emergency_contact_name: booking.emergency_contact_name ?? '',
        emergency_contact_number: booking.emergency_contact_number ?? '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/bookings/${booking.id}`, { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <Section title="Booking details">
                <Pair>
                    <Field
                        id="emergency_contact_name"
                        label="Emergency contact"
                        hint="Someone who isn't on the trip."
                        error={errors.emergency_contact_name}
                    >
                        <Input
                            id="emergency_contact_name"
                            maxLength={150}
                            aria-invalid={errors.emergency_contact_name ? true : undefined}
                            value={data.emergency_contact_name}
                            onChange={(event) => setData('emergency_contact_name', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="emergency_contact_number"
                        label="Emergency number"
                        hint="With the country code."
                        error={errors.emergency_contact_number}
                    >
                        <Input
                            id="emergency_contact_number"
                            type="tel"
                            maxLength={40}
                            aria-invalid={errors.emergency_contact_number ? true : undefined}
                            value={data.emergency_contact_number}
                            onChange={(event) => setData('emergency_contact_number', event.target.value)}
                        />
                    </Field>
                </Pair>
                <Field id="source" label="Where it came from" error={errors.source}>
                    <Select value={data.source} onValueChange={(source) => setData('source', source as BookingSource)}>
                        <SelectTrigger id="source" className="w-full sm:max-w-64">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {Object.entries(sourceNames).map(([source, name]) => (
                                <SelectItem key={source} value={source}>
                                    {name}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save details
                    </Button>
                </div>
            </Section>
        </form>
    );
}

function Terms({ title, text }: { title: string; text: string | null }) {
    return text ? (
        <details className="text-sm">
            <summary className="w-fit cursor-pointer py-1 hover:underline">{title}</summary>
            <p className="mt-2 break-words whitespace-pre-wrap text-muted-foreground">{text}</p>
        </details>
    ) : null;
}

function Notice({ children }: { children: ReactNode }) {
    return <p className="rounded-md border bg-card px-3 py-2 text-sm">{children}</p>;
}
