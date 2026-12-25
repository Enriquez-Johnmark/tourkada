import { Link, useForm, usePage } from '@inertiajs/react';
import { payable } from '@/components/extra-choices';
import { type BookingGuest, BookingGuests, guestName } from '@/components/booking-guests';
import { BookingStatusBadge } from '@/components/booking-status';
import { CancelButton, type CancellationFees } from '@/components/cancel-button';
import { actionNames, Changes, type Fields } from '@/components/changes';
import { CancellationRequests } from '@/components/cancellation-requests';
import { ConfirmButton } from '@/components/confirm-button';
import { DateQuestionNotice } from '@/components/date-question-notice';
import { Discounts } from '@/components/discounts';
import { EmergencyContact } from '@/components/emergency-contact';
import { ChangeButtons, ChangePanel } from '@/components/change-list';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { MoveRequests } from '@/components/move-requests';
import { Notice } from '@/components/notice';
import { GuestEmails } from '@/components/guest-emails';
import { GuestRequest } from '@/components/guest-request';
import { type BookingInvoice, BookingInvoices } from '@/components/booking-invoice';
import { type BookingMoney, BookingPayments } from '@/components/payments';
import { ReasonButton } from '@/components/reason-button';
import { SeatDialog } from '@/components/seat-dialog';
import { SeatsLeft } from '@/components/seats-left';
import { SoldWith } from '@/components/sold-with';
import { PickupChoice, pickupText } from '@/components/pickups';
import { RideDetailsFields } from '@/components/ride-details';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import {
    formatDateTime,
    formatDay,
    formatDiscount,
    formatPesos,
    formatTime,
    zoneName,
    plural,
    sourceNames,
} from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type {
    Booking,
    BookingSource,
    Departure,
    CancellationRequest,
    DateQuestion,
    DiscountRequest,
    GuestEmail,
    MoveRequest,
    SeatState,
    SharedProps,
    Taken,
    Pickup,
    RideDetails,
} from '@/types';

interface Entry {
    id: number;
    actor_name: string | null;
    action: string;
    before: Fields | null;
    after: Fields | null;
    created_at: string;
}

interface SignedWaiver {
    id: number;
    guest: string | null;
    signed_by: string | null;
    signed_at: string;
    body: string;
}

interface Props extends CancellationFees {
    booking: Booking;
    /** The lead guest, and how often they booked besides this. */
    customer: { id: number; other_bookings: number } | null;
    pickup: Pickup | null;
    pickups: Pickup[];
    /** Where a van picks its guests up and drops them off. Nothing for any other trip. */
    ride: RideDetails | null;
    departure: Departure;
    guests: BookingGuest[];
    state: SeatState;
    seats: Taken;
    is_open: boolean;
    can_hold: boolean;
    cutoff: string;
    history: Entry[];
    /** The agent who brought it. */
    agent: string | null;
    code: { id: number; code: string; agent: string | null } | null;
    requests: DiscountRequest[];
    cancellation_requests: CancellationRequest[];
    move_requests: MoveRequest[];
    /** What the guests still have to answer about their date. */
    question: DateQuestion | null;
    emails: GuestEmail[];
    payments: BookingMoney;
    /** Nothing while the company keeps no invoices here. */
    invoice: BookingInvoice | null;
    /** The payment receipt for the guest. */
    receipt_url: string | null;
    waivers: SignedWaiver[];
    /** Where the guests who haven't signed do so. */
    waiver_url: string | null;
    /** Who emails about this booking go to, if anyone. */
    recipient: string | null;
}

export default function Show({
    booking,
    departure,
    guests,
    pickup,
    pickups,
    ride,
    customer,
    state,
    seats,
    is_open,
    can_hold,
    cutoff,
    history,
    agent,
    code,
    requests,
    cancellation_requests,
    move_requests,
    question,
    emails,
    payments,
    invoice,
    receipt_url,
    waivers,
    waiver_url,
    recipient,
    fees,
    today,
    booked_on,
}: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const lead = guests.find((guest) => guest.is_lead);
    const staying = guests.filter((guest) => guest.state !== 'cancelled');
    const expired = staying.filter((guest) => guest.state === 'expired').length;
    const isWaiting = staying.some((guest) => guest.state !== 'confirmed');
    const isFinal = ['completed', 'cancelled', 'moved'].includes(departure.status);
    const total = staying.reduce((sum, guest) => sum + payable(guest), 0);
    const dialog = {
        booking,
        needsSeats: expired,
        seatsLeft: departure.capacity - seats.confirmed - seats.held,
    };

    return (
        <PortalLayout
            title={`Booking ${booking.reference}`}
            back={{ href: '/bookings', label: 'bookings' }}
            badges={<BookingStatusBadge state={state} />}
            actions={
                <>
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
            {question && <DateQuestionNotice question={question} departureId={departure.id} />}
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
            {booking.guest_details_deleted_at && (
                <Notice>The guests' details were deleted on {formatDateTime(booking.guest_details_deleted_at)}.</Notice>
            )}
            {agent && <Notice>Brought by {agent}, an agent.</Notice>}
            {customer !== null && customer.other_bookings > 0 && (
                <Notice>
                    The lead guest has {plural(customer.other_bookings, 'other booking')}.{' '}
                    <Link href={`/customers/${customer.id}`} className="underline underline-offset-4">
                        See this customer
                    </Link>
                </Notice>
            )}
            {booking.guest_request && (
                <Notice>
                    <strong className="font-semibold">The guests ask:</strong>{' '}
                    <span className="break-words whitespace-pre-wrap">{booking.guest_request}</span>
                </Notice>
            )}
            {booking.old_reference && (
                <Notice>
                    <strong className="font-semibold">Your old number:</strong>{' '}
                    <span className="break-words">{booking.old_reference}</span>
                </Notice>
            )}
            {booking.office_note && (
                <Notice>
                    <strong className="font-semibold">Office note:</strong>{' '}
                    <span className="break-words whitespace-pre-wrap">{booking.office_note}</span>
                </Notice>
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
                        {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                        {zoneName(departure.time_zone)}. Booking cutoff {formatDateTime(cutoff)}
                    </span>
                </p>
                <SeatsLeft seats={seats} departure={departure} />
            </div>
            {cancellation_requests.length > 0 && (
                <CancellationRequests
                    requests={cancellation_requests}
                    actions={(request) => (
                        <>
                            {!isFinal && (
                                <ConfirmButton
                                    label="Accept"
                                    title={request.is_everyone ? 'Cancel the whole booking?' : 'Cancel these guests?'}
                                    description={`${request.is_everyone ? '' : `${request.guests.join(', ')}. `}The seats are free at once, and the cancellation fee is ${formatPesos(request.fee_centavos)}. This can't be undone.`}
                                    href={`/cancellation-requests/${request.id}/acceptance`}
                                />
                            )}
                            <ReasonButton
                                label="Dismiss"
                                title="Dismiss this request?"
                                description="Only for a duplicate or a mistake. Guests may always cancel."
                                hint="The person who asked sees this."
                                keep="Go back"
                                href={`/cancellation-requests/${request.id}/dismissal`}
                            />
                        </>
                    )}
                />
            )}
            {move_requests.length > 0 && (
                <MoveRequests requests={move_requests} total={total} canApprove={is_open && question === null} />
            )}
            <section className="grid gap-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="text-lg font-semibold tracking-tight tabular-nums">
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
            <BookingPayments bookingId={booking.id} payments={payments} receiptUrl={receipt_url} />
            {invoice && (
                <BookingInvoices bookingId={booking.id} invoice={invoice} leadGuest={lead ? guestName(lead) : null} />
            )}
            {(code || requests.length > 0) && (
                <Section title="Discounts">
                    <Discounts
                        given={[
                            ...(code
                                ? [
                                      {
                                          from: `Code ${code.code}${code.agent ? ` of ${code.agent}` : ''}`,
                                          discount: booking.code_discount,
                                      },
                                  ]
                                : []),
                            ...(booking.approved_discount
                                ? [{ from: 'Approved for the agent', discount: booking.approved_discount }]
                                : []),
                        ]}
                        requests={requests}
                        actions={(request) =>
                            state !== 'cancelled' && (
                                <div className="flex flex-wrap gap-2">
                                    <ConfirmButton
                                        label="Approve"
                                        title={`Give ${formatDiscount(request.discount)} on this booking?`}
                                        description="It comes off each guest's price. If the booking has another discount, only the larger one applies."
                                        href={`/discount-requests/${request.id}/approval`}
                                    />
                                    <ReasonButton
                                        label="Refuse"
                                        title="Refuse this discount?"
                                        description="The price stays the same."
                                        hint="The agent sees this."
                                        keep="Go back"
                                        href={`/discount-requests/${request.id}/refusal`}
                                    />
                                </div>
                            )
                        }
                    />
                </Section>
            )}
            <BookingDetails
                booking={booking}
                pickup={pickup}
                pickups={pickups}
                ride={ride}
                departsOn={departure.departs_on}
            />
            <SoldWith booking={booking} />
            {(waivers.length > 0 || waiver_url) && (
                <section className="grid gap-3">
                    <h2 className="text-lg font-semibold tracking-tight">Waiver</h2>
                    {waiver_url && (
                        <p className="max-w-prose text-sm">
                            Someone still has to sign. Guests get the link in their emails, or can{' '}
                            <a href={waiver_url} className="font-medium underline">
                                sign on this screen
                            </a>
                            .
                        </p>
                    )}
                    {waivers.length > 0 && (
                        <ul className="divide-y rounded-lg border bg-card">
                            {waivers.map(({ id, guest, signed_by, signed_at, body }) => (
                                <li key={id} className="px-4 py-3 text-sm">
                                    <p className="font-medium break-words">{guest ?? 'No name'}</p>
                                    <p className="break-words text-muted-foreground">
                                        Signed{signed_by && ` by ${signed_by}`} on {formatDateTime(signed_at)}
                                    </p>
                                    <details>
                                        <summary className="flex min-h-11 cursor-pointer items-center underline underline-offset-4">
                                            What they signed
                                        </summary>
                                        <p className="max-w-prose pb-2 break-words whitespace-pre-line">{body}</p>
                                    </details>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            )}
            <section className="grid gap-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="text-lg font-semibold tracking-tight">Emails</h2>
                    {state === 'confirmed' && is_open && recipient && (
                        <SendConfirmation
                            path={`/bookings/${booking.id}/confirmation-email`}
                            recipient={recipient}
                            sentAt={
                                emails.find(
                                    ({ kind, status }) =>
                                        kind === 'confirmation' && (status === 'sent' || status === 'queued'),
                                )?.created_at
                            }
                        />
                    )}
                </div>
                {!recipient && state !== 'cancelled' && (
                    <Notice>
                        Nobody can be emailed about this booking. Add an email address to the lead guest, or call them.
                    </Notice>
                )}
                {emails.length > 0 ? (
                    <GuestEmails emails={emails} />
                ) : (
                    recipient && <p className="text-sm text-muted-foreground">Nothing was sent yet.</p>
                )}
            </section>
            <section className="grid gap-3">
                <h2 className="text-lg font-semibold tracking-tight">History</h2>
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

function SendConfirmation({ path, recipient, sentAt }: { path: string; recipient: string; sentAt?: string }) {
    return (
        <ConfirmButton
            label={sentAt ? 'Send confirmation again' : 'Send confirmation'}
            title={sentAt ? 'Send the confirmation again?' : 'Send the confirmation?'}
            description={
                sentAt
                    ? `It was sent ${formatDateTime(sentAt)}. Another one goes to ${recipient}.`
                    : `It goes to ${recipient}, with the trip's details, the total and your terms.`
            }
            href={path}
            data={{ again: sentAt !== undefined }}
        />
    );
}

interface DetailsProps {
    booking: Booking;
    pickup: Pickup | null;
    pickups: Pickup[];
    ride: RideDetails | null;
    departsOn: string;
}

function BookingDetails(props: DetailsProps) {
    const { booking, pickup, pickups, ride, departsOn } = props;
    const rides = ride && [
        ['Pick-up', ride.pickup_address],
        ['Drop-off', ride.dropoff_address],
        ['Flight number', ride.flight_number],
    ];
    const shared =
        pickups.length > 0 || pickup
            ? [['Pick-up', pickup ? pickupText(pickup, departsOn) : 'At the meeting point']]
            : [];

    return (
        <ChangePanel
            title="Booking details"
            facts={[
                [
                    'Emergency contact',
                    [booking.emergency_contact_name, booking.emergency_contact_number].filter(Boolean).join(', '),
                ],
                ...((rides ?? shared) as [string, string | null][]),
                ['Requests', booking.guest_request],
                ['Office note', booking.office_note],
                ['Where it came from', sourceNames[booking.source]],
            ]}
        >
            {(close) => <DetailsForm {...props} onClose={close} />}
        </ChangePanel>
    );
}

function DetailsForm({ booking, pickup, pickups, ride, departsOn, onClose }: DetailsProps & { onClose: () => void }) {
    const form = useForm({
        source: booking.source,
        emergency_contact_name: booking.emergency_contact_name ?? '',
        emergency_contact_number: booking.emergency_contact_number ?? '',
        guest_request: booking.guest_request ?? '',
        pickup_place: ride ? '' : (pickup?.place ?? ''),
        pickup_address: ride?.pickup_address ?? '',
        dropoff_address: ride?.dropoff_address ?? '',
        flight_number: ride?.flight_number ?? '',
        office_note: booking.office_note ?? '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/bookings/${booking.id}`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <EmergencyContact data={data} onChange={(changes) => setData({ ...data, ...changes })} errors={errors} />
            {ride ? (
                <RideDetailsFields
                    data={data}
                    onChange={(changes) => setData({ ...data, ...changes })}
                    errors={errors}
                    isOffice
                />
            ) : (
                <PickupChoice
                    pickups={pickups}
                    current={pickup}
                    departsOn={departsOn}
                    value={data.pickup_place}
                    onChange={(place) => setData('pickup_place', place)}
                    error={errors.pickup_place}
                    className="h-11 sm:max-w-96 md:h-10"
                />
            )}
            <GuestRequest
                value={data.guest_request}
                onChange={(text) => setData('guest_request', text)}
                error={errors.guest_request}
            />
            <Field
                id="office_note"
                label="Office note"
                hint="Only Managers and Admins read this. Guests, agents and field staff never do."
                error={errors.office_note}
            >
                <Textarea
                    id="office_note"
                    maxLength={2000}
                    aria-invalid={errors.office_note ? true : undefined}
                    value={data.office_note}
                    onChange={(event) => setData('office_note', event.target.value)}
                />
            </Field>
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
            <ChangeButtons label="Save details" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
