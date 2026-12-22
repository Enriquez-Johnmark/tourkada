import { Link, useForm, usePage } from '@inertiajs/react';
import { guestName, missingDetails } from '@/components/booking-guests';
import { BookingStatusBadge } from '@/components/booking-status';
import { EmergencyContact } from '@/components/emergency-contact';
import { FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Notice } from '@/components/notice';
import { ReasonButton } from '@/components/reason-button';
import { SoldWith } from '@/components/sold-with';
import { TripCard } from '@/components/trip-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatPesos, plural, rateName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Booking as FullBooking, Guest, SeatState, SharedProps, Trip } from '@/types';

type AgentBooking = Pick<
    FullBooking,
    | 'id'
    | 'reference'
    | 'emergency_contact_name'
    | 'emergency_contact_number'
    | 'booking_terms'
    | 'cancellation_policy'
    | 'cancellation_fees'
    | 'non_refundable_centavos'
>;

type AgentGuest = Omit<
    Guest,
    'confirmed_at' | 'cancellation_reason' | 'arrived_at' | 'no_show_at' | 'no_show_override_reason'
> & { state: SeatState };

interface Props {
    booking: AgentBooking;
    departure: Trip;
    guests: AgentGuest[];
    state: SeatState;
    can_edit: boolean;
    can_add: boolean;
    can_cancel: boolean;
}

export default function Booking({ booking, departure, guests, state, can_edit, can_add, can_cancel }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/agent/bookings/${booking.id}`;
    const staying = guests.filter((guest) => guest.state !== 'cancelled');
    const total = staying.reduce((sum, guest) => sum + guest.price_centavos, 0);

    return (
        <PortalLayout
            title={`Booking ${booking.reference}`}
            actions={
                <>
                    <BookingStatusBadge state={state} />
                    {can_cancel && (
                        <ReasonButton
                            label="Cancel booking"
                            title={`Cancel booking ${booking.reference}?`}
                            description={`${plural(staying.length, 'seat is', 'seats are')} free at once. This can't be undone.`}
                            hint="The company sees it in the booking's history."
                            keep="Keep booking"
                            href={`${path}/cancellation`}
                        />
                    )}
                </>
            }
        >
            <FieldError message={errors.status} />
            {departure.status === 'cancelled' && (
                <Notice>The company cancelled this departure. Reason: {departure.cancellation_reason}</Notice>
            )}
            {can_edit && state === 'held' && (
                <Notice>
                    The company still has to confirm this booking. Its seats are held until the time shown below.
                </Notice>
            )}
            {can_edit && state === 'expired' && (
                <Notice>
                    The hold ran out before the company confirmed it, so anyone can take the seats now. Ask the company
                    to hold them again, or make a new booking.
                </Notice>
            )}
            {can_edit && state === 'confirmed' && (
                <Notice>The company confirmed this booking. To cancel it or change a price, ask them.</Notice>
            )}
            <TripCard trip={departure} />
            <section className="grid gap-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="font-semibold tabular-nums">
                        {plural(staying.length, 'guest')}, {formatPesos(total)}
                    </h2>
                    {can_add && (
                        <Button variant="outline" asChild>
                            <Link href={`${path}/guests/create`}>Add a guest</Link>
                        </Button>
                    )}
                </div>
                <ul className="divide-y rounded-lg border bg-card">
                    {guests.map((guest, index) => {
                        const name = guestName(guest) || `Guest ${index + 1}`;
                        const missing = missingDetails(guest);

                        return (
                            <li
                                key={guest.id}
                                className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3"
                            >
                                <div className="grid gap-1 text-sm">
                                    <p className="flex flex-wrap items-center gap-2">
                                        <span className="text-base font-medium">{name}</span>
                                        {guest.is_lead && <Badge variant="secondary">Lead guest</Badge>}
                                        <BookingStatusBadge state={guest.state} />
                                    </p>
                                    <p className="text-muted-foreground tabular-nums">
                                        {rateName(guest.rate_name)}, {formatPesos(guest.price_centavos)}
                                    </p>
                                    {guest.state === 'held' && guest.held_until && (
                                        <p>Seat held until {formatDateTime(guest.held_until)}</p>
                                    )}
                                    {guest.cancellation_fee_centavos !== null && (
                                        <p>Cancellation fee {formatPesos(guest.cancellation_fee_centavos)}</p>
                                    )}
                                    {guest.state !== 'cancelled' && missing.length > 0 && (
                                        <p className="text-muted-foreground">Still needed: {missing.join(', ')}</p>
                                    )}
                                </div>
                                {can_edit && guest.state !== 'cancelled' && (
                                    <Button variant="outline" asChild>
                                        <Link
                                            href={`${path}/guests/${guest.id}/edit`}
                                            aria-label={`Edit details: ${name}`}
                                        >
                                            Edit details
                                        </Link>
                                    </Button>
                                )}
                            </li>
                        );
                    })}
                </ul>
            </section>
            {can_edit && <EmergencyContactForm booking={booking} />}
            <SoldWith booking={booking} />
        </PortalLayout>
    );
}

function EmergencyContactForm({ booking }: { booking: AgentBooking }) {
    const form = useForm({
        emergency_contact_name: booking.emergency_contact_name ?? '',
        emergency_contact_number: booking.emergency_contact_number ?? '',
    });

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/agent/bookings/${booking.id}`, { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <Section title="Booking details">
                <EmergencyContact
                    data={form.data}
                    onChange={(changes) => form.setData({ ...form.data, ...changes })}
                    errors={form.errors}
                />
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save details
                    </Button>
                </div>
            </Section>
        </form>
    );
}
