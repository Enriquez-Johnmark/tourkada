import { useState } from 'react';
import { Link, useForm, usePage } from '@inertiajs/react';
import { ExtrasLine, payable } from '@/components/extra-choices';
import { guestName, missingDetails } from '@/components/booking-guests';
import { BookingStatusBadge } from '@/components/booking-status';
import { AskToCancel } from '@/components/ask-to-cancel';
import { CancellationRequests } from '@/components/cancellation-requests';
import { ConfirmButton } from '@/components/confirm-button';
import { DiscountFields, discountData, discountToSend } from '@/components/discount-fields';
import { DateQuestionNotice } from '@/components/date-question-notice';
import { Discounts, GuestPrice } from '@/components/discounts';
import { EmergencyContact } from '@/components/emergency-contact';
import { GuestRequest } from '@/components/guest-request';
import { ChangeButtons, ChangePanel } from '@/components/change-list';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Notice } from '@/components/notice';
import { ReasonButton } from '@/components/reason-button';
import { SoldWith } from '@/components/sold-with';
import { TripCard } from '@/components/trip-card';
import { Badge } from '@/components/ui/badge';
import { PickupChoice, pickupText } from '@/components/pickups';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatPesos, plural, rateName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type {
    Booking as FullBooking,
    CancellationRequest,
    DateQuestion,
    DiscountRequest,
    Guest,
    SeatState,
    SharedProps,
    Trip,
    Pickup,
} from '@/types';

type AgentBooking = Pick<
    FullBooking,
    | 'id'
    | 'reference'
    | 'code_discount'
    | 'approved_discount'
    | 'emergency_contact_name'
    | 'emergency_contact_number'
    | 'guest_request'
    | 'booking_terms'
    | 'cancellation_policy'
    | 'cancellation_fees'
    | 'non_refundable_centavos'
> & { affiliate_code: string | null };

type AgentGuest = Omit<
    Guest,
    'confirmed_at' | 'cancellation_reason' | 'arrived_at' | 'no_show_at' | 'no_show_override_reason'
> & { state: SeatState };

interface Props {
    booking: AgentBooking;
    pickup: Pickup | null;
    pickups: Pickup[];
    departure: Trip;
    guests: AgentGuest[];
    requests: DiscountRequest[];
    state: SeatState;
    can_edit: boolean;
    can_add: boolean;
    can_cancel: boolean;
    can_ask_to_cancel: boolean;
    cancellation_requests: CancellationRequest[];
    /** What the guests still have to answer about their date. */
    question: DateQuestion | null;
    fees: Record<string, number>;
}

export default function Booking({
    booking,
    departure,
    guests,
    pickup,
    pickups,
    requests,
    state,
    can_edit,
    can_add,
    can_cancel,
    can_ask_to_cancel,
    cancellation_requests,
    question,
    fees,
}: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/agent/bookings/${booking.id}`;
    const staying = guests.filter((guest) => guest.state !== 'cancelled');
    const total = staying.reduce((sum, guest) => sum + payable(guest), 0);

    return (
        <PortalLayout
            title={`Booking ${booking.reference}`}
            back={{ href: '/agent/bookings', label: 'bookings' }}
            badges={<BookingStatusBadge state={state} />}
            actions={
                <>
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
                    {can_ask_to_cancel && !cancellation_requests.some((request) => request.status === 'pending') && (
                        <AskToCancel
                            href={`${path}/cancellation-request`}
                            guests={guests.flatMap((guest, index) =>
                                guest.state === 'cancelled'
                                    ? []
                                    : [{ id: guest.id, name: guestName(guest) || `Guest ${index + 1}` }],
                            )}
                            fees={fees}
                        />
                    )}
                </>
            }
        >
            <FieldError message={errors.status} />
            {question && <DateQuestionNotice question={question} />}
            {cancellation_requests.length > 0 && (
                <CancellationRequests
                    requests={cancellation_requests}
                    actions={() => (
                        <ConfirmButton
                            label="Withdraw"
                            title="Withdraw your request?"
                            description="Everyone on it stays on the booking. A new request counts from the day you make it."
                            href={`${path}/cancellation-request`}
                            method="delete"
                        />
                    )}
                />
            )}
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
                <Notice>The company confirmed this booking. To change a price, ask them.</Notice>
            )}
            <TripCard trip={departure} />
            <section className="grid gap-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="text-lg font-semibold tracking-tight tabular-nums">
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
                                        {rateName(guest.rate_name)},{' '}
                                        <GuestPrice price={guest.price_centavos} discount={guest.discount_centavos} />
                                    </p>
                                    {guest.state !== 'cancelled' && <ExtrasLine extras={guest.extras} />}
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
            {(can_edit || requests.length > 0) && (
                <Section title="Discount">
                    <Discounts
                        given={[
                            ...(booking.affiliate_code
                                ? [{ from: `Code ${booking.affiliate_code}`, discount: booking.code_discount }]
                                : []),
                            ...(booking.approved_discount
                                ? [{ from: 'Approved by the company', discount: booking.approved_discount }]
                                : []),
                        ]}
                        requests={requests}
                    />
                    {can_edit && !requests.some((request) => request.status === 'pending') && (
                        <AskForDiscount bookingId={booking.id} />
                    )}
                </Section>
            )}
            {can_edit && (
                <BookingDetails booking={booking} pickup={pickup} pickups={pickups} departsOn={departure.departs_on} />
            )}
            <SoldWith booking={booking} />
        </PortalLayout>
    );
}

interface DetailsProps {
    booking: AgentBooking;
    pickup: Pickup | null;
    pickups: Pickup[];
    departsOn: string;
}

function BookingDetails(props: DetailsProps) {
    const { booking, pickup, pickups, departsOn } = props;

    return (
        <ChangePanel
            title="Booking details"
            facts={[
                [
                    'Emergency contact',
                    [booking.emergency_contact_name, booking.emergency_contact_number].filter(Boolean).join(', '),
                ],
                ...(pickups.length > 0 || pickup
                    ? [['Pick-up', pickup ? pickupText(pickup, departsOn) : 'At the meeting point'] as [string, string]]
                    : []),
                ['Requests', booking.guest_request],
            ]}
        >
            {(close) => <DetailsForm {...props} onClose={close} />}
        </ChangePanel>
    );
}

function DetailsForm({ booking, pickup, pickups, departsOn, onClose }: DetailsProps & { onClose: () => void }) {
    const form = useForm({
        emergency_contact_name: booking.emergency_contact_name ?? '',
        emergency_contact_number: booking.emergency_contact_number ?? '',
        guest_request: booking.guest_request ?? '',
        pickup_place: pickup?.place ?? '',
    });

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/agent/bookings/${booking.id}`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <EmergencyContact
                data={form.data}
                onChange={(changes) => form.setData({ ...form.data, ...changes })}
                errors={form.errors}
            />
            <PickupChoice
                pickups={pickups}
                current={pickup}
                departsOn={departsOn}
                value={form.data.pickup_place}
                onChange={(place) => form.setData('pickup_place', place)}
                error={form.errors.pickup_place}
                className="h-11 sm:max-w-96 md:h-10"
            />
            <GuestRequest
                value={form.data.guest_request}
                onChange={(text) => form.setData('guest_request', text)}
                error={form.errors.guest_request}
            />
            <ChangeButtons label="Save details" processing={form.processing} onCancel={onClose} />
        </form>
    );
}

function AskForDiscount({ bookingId }: { bookingId: number }) {
    const [isOpen, setIsOpen] = useState(false);
    const form = useForm({ ...discountData(null, 'percent'), reason: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    form.transform((data) => ({ ...discountToSend(data), reason: data.reason }));

    if (!isOpen) {
        return (
            <div>
                <Button type="button" variant="outline" onClick={() => setIsOpen(true)}>
                    Ask for a discount
                </Button>
            </div>
        );
    }

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/agent/bookings/${bookingId}/discount-requests`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => {
                        form.reset();
                        setIsOpen(false);
                    },
                });
            }}
        >
            <DiscountFields data={data} onChange={(changes) => setData({ ...data, ...changes })} errors={errors} />
            <Field
                id="reason"
                label="Reason"
                hint="The company reads this before it decides. The price stays the same until then."
                error={errors.reason}
            >
                <Textarea
                    id="reason"
                    rows={2}
                    maxLength={500}
                    required
                    aria-invalid={errors.reason ? true : undefined}
                    value={data.reason}
                    onChange={(event) => setData('reason', event.target.value)}
                />
            </Field>
            <div className="flex flex-wrap gap-2">
                <Button type="submit" disabled={form.processing}>
                    Send request
                </Button>
                <Button type="button" variant="outline" onClick={() => setIsOpen(false)}>
                    Never mind
                </Button>
            </div>
        </form>
    );
}
