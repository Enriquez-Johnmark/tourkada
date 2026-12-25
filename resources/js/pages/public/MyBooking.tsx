import { Link, router, useForm, usePage } from '@inertiajs/react';
import { ReceiptText, Ticket as TicketIcon } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { type Buyer, BuyerFields, typedBuyer } from '@/components/buyer-fields';
import { ExtrasLine } from '@/components/extra-choices';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { GuestRequest } from '@/components/guest-request';
import { SitePage } from '@/components/site-page';
import { Terms } from '@/components/terms';
import { tripTimes } from '@/components/tour-dates';
import { RideDetailsFields } from '@/components/ride-details';
import { RideStops } from '@/components/ride-stops';
import { PickupChoice, pickupText } from '@/components/pickups';
import { FeesOnTheDay } from '@/components/local-fees';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
    countryName,
    formatDate,
    formatDateTime,
    formatDay,
    formatDays,
    formatPesos,
    formatTime,
    plural,
    rateName,
} from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type {
    CancellationRequest,
    Extra,
    LocalFee,
    Money,
    RideDetails,
    SeatState,
    SharedProps,
    Terms as TermsShape,
    Pickup,
} from '@/types';

export interface MyTrip {
    title: string;
    slug: string;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
    meeting_point: string | null;
    check_in_info: string | null;
    status: string;
    /** A van with its driver for only this group. */
    is_ride: boolean;
}

interface Limited {
    guests: { name: string; state: SeatState }[];
    /** The lead guest's address, mostly hidden. */
    code_goes_to: string | null;
}

interface MyGuest {
    id: number;
    is_lead: boolean;
    name: string;
    state: SeatState;
    rate_name: string | null;
    price_centavos: number;
    discount_centavos: number;
    extras: Extra[];
    cancellation_fee_centavos: number | null;
    birthday: string | null;
    nationality: string | null;
    email: string | null;
    contact_number: string | null;
    whatsapp_number: string | null;
    address: string | null;
}

interface MyInvoice {
    /** Not once the invoice is written. */
    can_ask: boolean;
    buyer: Buyer | null;
    lines: { number: string; issued_on: string }[];
}

interface Everything {
    guests: MyGuest[];
    total_centavos: number;
    emergency_contact_name: string | null;
    emergency_contact_number: string | null;
    guest_request: string | null;
    pickup: Pickup | null;
    pickups: Pickup[];
    /** Where the van picks them up and drops them off. Nothing for any other trip. */
    ride: RideDetails | null;
    can_change: boolean;
    can_add: boolean;
    can_move: boolean;
    ticket_url: string | null;
    waiver_url: string | null;
    /** Where the guests of this date talk to each other. */
    group_chat_url: string | null;
    /** Where to see how to pay, while something is left. */
    pay_url: string | null;
    /** What they booked and paid, to keep or print. */
    receipt_url: string | null;
    /** Nothing at a company that keeps no invoices here. */
    invoice: MyInvoice | null;
    money: Money;
    local_fees: LocalFee[];
    /** Where to answer the company's question about the date. */
    answer_url: string | null;
    moving: {
        departs_on: string;
        departure_time: string;
        time_zone: string;
        asked_on: string;
        total_centavos: number;
    } | null;
    cancelling: CancellationRequest | null;
    days_left_when_moved: number | null;
    terms: TermsShape;
}

type Props = {
    reference: string;
    state: SeatState;
    held_until: string | null;
    trip: MyTrip;
} & ({ is_verified: false; details: Limited } | { is_verified: true; details: Everything });

const stateNames: Record<SeatState, string> = {
    held: 'Waiting for us to confirm',
    confirmed: 'Confirmed',
    expired: 'No longer held',
    cancelled: 'Cancelled',
};

export default function MyBooking(props: Props) {
    const { reference, state, held_until, trip } = props;
    const { errors, site } = usePage<SharedProps & { errors: Record<string, string> }>().props;

    return (
        <SitePage title={`Booking ${reference}`} intro={trip.title}>
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16">
                <div className="grid min-w-0 content-start gap-12">
                    <section aria-labelledby="trip" className="grid gap-3 text-lg">
                        <h2 id="trip" className="text-3xl font-bold tracking-tight">
                            {trip.status === 'cancelled' ? 'This trip is cancelled' : stateNames[state]}
                        </h2>
                        <p>{tripTimes(trip, trip.is_ride ? 'pick-up at' : undefined)}</p>
                        {props.is_verified && props.details.ride?.pickup_address ? (
                            <RideStops ride={props.details.ride} />
                        ) : props.is_verified && props.details.pickup ? (
                            <p>Pick-up: {pickupText(props.details.pickup, trip.departs_on)}</p>
                        ) : (
                            trip.meeting_point && (
                                <p>{trip.is_ride ? `From ${trip.meeting_point}` : `Meet at ${trip.meeting_point}`}</p>
                            )
                        )}
                        {trip.check_in_info && (
                            <p className="max-w-prose text-base whitespace-pre-line">{trip.check_in_info}</p>
                        )}
                        {state === 'held' && held_until && trip.status !== 'cancelled' && (
                            <p className="max-w-prose text-base">
                                We hold your {trip.is_ride ? 'van' : 'seats'} until {formatDateTime(held_until)}.{' '}
                                {site.has.payments
                                    ? 'We confirm your booking when your payment is here. The email we sent you says how to pay.'
                                    : 'We write to you when your booking is confirmed, with how to pay.'}
                            </p>
                        )}
                        {state === 'expired' && (
                            <p className="max-w-prose text-base">
                                We didn't confirm this booking in time, so the {trip.is_ride ? 'van is' : 'seats are'}{' '}
                                open to others again. Contact us if you still want to come.
                            </p>
                        )}
                        <FieldError message={errors.status} />
                    </section>
                    {props.is_verified ? (
                        <Details reference={reference} details={props.details} departsOn={trip.departs_on} />
                    ) : (
                        <LimitedGuests guests={props.details.guests} />
                    )}
                </div>
                <aside className="grid content-start gap-10">
                    {props.is_verified ? (
                        <ChangeTrip details={props.details} />
                    ) : (
                        <Unlock sendsTo={props.details.code_goes_to} />
                    )}
                    <Button
                        variant="outline"
                        className="h-11 w-fit text-base"
                        onClick={() => router.delete('/my-booking')}
                    >
                        Close this booking
                    </Button>
                </aside>
            </div>
        </SitePage>
    );
}

function LimitedGuests({ guests }: { guests: Limited['guests'] }) {
    return (
        <section aria-labelledby="guests" className="grid gap-3">
            <h2 id="guests" className="text-2xl font-bold tracking-tight">
                {plural(guests.filter((guest) => guest.state !== 'cancelled').length, 'guest')}
            </h2>
            <ul className="divide-y border-y">
                {guests.map((guest, index) => (
                    <li key={index} className="flex min-h-12 flex-wrap items-center justify-between gap-x-4 py-2">
                        <span className="font-medium">{guest.name}</span>
                        {guest.state === 'cancelled' && <span>Cancelled</span>}
                    </li>
                ))}
            </ul>
            <p className="max-w-prose text-muted-foreground">
                We hide names and details until you enter the code from your email.
            </p>
        </section>
    );
}

/** Ask for the code, then type it. */
function Unlock({ sendsTo }: { sendsTo: string | null }) {
    const { flash } = usePage<SharedProps>();
    const send = useForm({});
    const form = useForm({ code: '' });
    const wasSent = flash.code_sent === true || form.data.code !== '';
    const problem = form.errors.code ?? (send.errors as Record<string, string | undefined>).code;

    return (
        <section aria-labelledby="unlock" className="grid gap-4 rounded-3xl bg-(--brand-panel) p-6">
            <h2 id="unlock" className="text-2xl font-bold tracking-tight">
                See and change everything
            </h2>
            {sendsTo ? (
                <>
                    <p>
                        We send a code to the lead guest's email, <strong>{sendsTo}</strong>. It works for 10 minutes.
                    </p>
                    <Button
                        variant={wasSent ? 'outline' : 'default'}
                        className="h-12 text-base"
                        disabled={send.processing}
                        onClick={() => send.post('/my-booking/code', { preserveScroll: true, preserveState: true })}
                    >
                        {wasSent ? 'Send another code' : 'Email me a code'}
                    </Button>
                    {flash.code_sent === true && (
                        <p role="status" className="font-medium">
                            The code is on its way. Look in your spam folder too.
                        </p>
                    )}
                    <form
                        className="grid gap-3"
                        onSubmit={(event) => {
                            event.preventDefault();
                            form.put('/my-booking/code', { preserveScroll: true, onError: focusFirstError });
                        }}
                    >
                        <Field id="code" label="Code from the email" error={problem}>
                            <Input
                                id="code"
                                className="h-12 bg-white font-display text-xl font-bold tracking-[0.2em] tabular-nums"
                                required
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                maxLength={7}
                                aria-invalid={problem ? true : undefined}
                                value={form.data.code}
                                onChange={(event) => form.setData('code', event.target.value)}
                            />
                        </Field>
                        <Button
                            type="submit"
                            variant={wasSent ? 'default' : 'outline'}
                            className="h-12 text-base"
                            disabled={form.processing}
                        >
                            Open my booking
                        </Button>
                    </form>
                </>
            ) : (
                <p>
                    This booking has no email address, so we can't send a code.{' '}
                    <a href="#contact" className="font-medium underline underline-offset-4">
                        Contact us
                    </a>{' '}
                    to see or change it.
                </p>
            )}
        </section>
    );
}

function Details({ reference, details, departsOn }: { reference: string; details: Everything; departsOn: string }) {
    const staying = details.guests.filter((guest) => guest.state !== 'cancelled');
    // The driver only needs one name and number...
    const listed = details.ride ? details.guests.filter((guest) => guest.is_lead) : details.guests;

    return (
        <>
            {details.ticket_url && (
                <Button asChild className="h-14 w-fit px-7 text-base font-semibold">
                    <a href={details.ticket_url}>
                        <TicketIcon />
                        Open my ticket
                    </a>
                </Button>
            )}
            {details.pay_url && (
                <div className="flex flex-wrap items-center justify-between gap-4 rounded-3xl bg-(--brand-panel) px-6 py-5 text-lg">
                    <p className="max-w-[40ch] tabular-nums">
                        {details.money.waiting_centavos > 0
                            ? 'We are checking your payment.'
                            : details.money.due_now_centavos > 0
                              ? `Pay ${formatPesos(details.money.due_now_centavos)} now to keep your ${details.ride ? 'van' : 'seats'}.`
                              : `${formatPesos(details.money.left_centavos)} is left to pay.`}
                    </p>
                    <Button asChild variant="outline" className="h-12 px-6 text-base">
                        <a href={details.pay_url}>
                            {details.money.waiting_centavos > 0 ? 'See your payments' : 'See how to pay'}
                        </a>
                    </Button>
                </div>
            )}
            {details.can_change && (
                <FeesOnTheDay
                    fees={details.local_fees}
                    guests={details.guests.filter((guest) => guest.state !== 'cancelled').length}
                />
            )}
            {details.waiver_url && (
                <div className="flex flex-wrap items-center justify-between gap-4 rounded-3xl bg-(--brand-panel) px-6 py-5 text-lg">
                    <p className="max-w-[40ch]">Before the trip, every guest signs our waiver.</p>
                    <Button asChild variant="outline" className="h-12 px-6 text-base">
                        <a href={details.waiver_url}>Read and sign</a>
                    </Button>
                </div>
            )}
            {details.group_chat_url && (
                <div className="flex flex-wrap items-center justify-between gap-4 rounded-3xl bg-(--brand-panel) px-6 py-5 text-lg">
                    <p className="max-w-[40ch]">
                        Meet the others before you go. Everyone in the chat can see your name and number.
                    </p>
                    <Button asChild variant="outline" className="h-12 px-6 text-base">
                        <a href={details.group_chat_url} target="_blank" rel="noreferrer">
                            Join the group chat
                        </a>
                    </Button>
                </div>
            )}
            <section aria-labelledby="guests" className="grid gap-4">
                <h2 id="guests" className="text-2xl font-bold tracking-tight">
                    {plural(staying.length, 'guest')}, {formatPesos(details.total_centavos)} in all
                </h2>
                <ul className="divide-y border-y">
                    {listed.map((guest) => (
                        <GuestRow
                            key={guest.id}
                            guest={guest}
                            canChange={details.can_change && !details.ride}
                            priceText={details.ride ? 'The price is for the whole van' : undefined}
                        />
                    ))}
                </ul>
                {details.can_add && (
                    <Button asChild variant="outline" className="h-12 w-fit px-5 text-base">
                        <Link href="/my-booking/guests/create">Add a guest</Link>
                    </Button>
                )}
            </section>
            {(details.receipt_url || details.invoice) && (
                <Papers receiptUrl={details.receipt_url} invoice={details.invoice} />
            )}
            <TripDetails key={reference} details={details} departsOn={departsOn} />
            <section aria-labelledby="terms" className="grid gap-5">
                <h2 id="terms" className="text-2xl font-bold tracking-tight">
                    Terms you accepted
                </h2>
                <Terms terms={details.terms} />
                {details.days_left_when_moved !== null && <MovedFees days={details.days_left_when_moved} />}
            </section>
        </>
    );
}

/** What someone needs for their books: the receipt, and an invoice in the right name. */
function Papers({ receiptUrl, invoice }: { receiptUrl: string | null; invoice: MyInvoice | null }) {
    const [isOpen, setIsOpen] = useState(false);

    return (
        <section aria-labelledby="papers" className="grid gap-4">
            <h2 id="papers" className="text-2xl font-bold tracking-tight">
                {receiptUrl && invoice ? 'Receipt and invoice' : invoice ? 'Invoice' : 'Receipt'}
            </h2>
            {receiptUrl && (
                <Button asChild variant="outline" className="h-12 w-fit px-5 text-base">
                    <a href={receiptUrl}>
                        <ReceiptText />
                        Open your payment receipt
                    </a>
                </Button>
            )}
            {invoice?.lines.map((line) => (
                <p key={line.number}>
                    We wrote invoice {line.number} on {formatDay(line.issued_on)}. Ask us for it if you don’t have it.
                </p>
            ))}
            {invoice?.buyer && !isOpen && (
                <p className="max-w-prose break-words whitespace-pre-line">
                    <span className="block text-muted-foreground">The invoice is for</span>
                    <strong>{invoice.buyer.name}</strong>
                    {`\n${invoice.buyer.address}`}
                    {invoice.buyer.tax_number && `\nTIN ${invoice.buyer.tax_number}`}
                </p>
            )}
            {invoice?.can_ask &&
                (isOpen ? (
                    <InvoiceForm buyer={invoice.buyer} onClose={() => setIsOpen(false)} />
                ) : (
                    <div className="grid gap-3">
                        {!invoice.buyer && (
                            <p className="max-w-prose text-muted-foreground">
                                Do you need an invoice, such as for your company? Tell us whose name goes on it.
                            </p>
                        )}
                        <div className="flex flex-wrap gap-3">
                            <Button variant="outline" className="h-12 px-5 text-base" onClick={() => setIsOpen(true)}>
                                {invoice.buyer ? 'Change the name' : 'Ask for an invoice'}
                            </Button>
                            {invoice.buyer && (
                                <Button
                                    variant="ghost"
                                    className="h-12 px-5 text-base"
                                    onClick={() =>
                                        router.delete('/my-booking/invoice-details', { preserveScroll: true })
                                    }
                                >
                                    I don’t need it any more
                                </Button>
                            )}
                        </div>
                    </div>
                ))}
        </section>
    );
}

function InvoiceForm({ buyer, onClose }: { buyer: Buyer | null; onClose: () => void }) {
    const form = useForm({ buyer: typedBuyer(buyer) });

    return (
        <form
            className="grid max-w-prose gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/my-booking/invoice-details', {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <BuyerFields
                isLarge
                buyer={form.data.buyer}
                onChange={(changes) => form.setData('buyer', { ...form.data.buyer, ...changes })}
                errors={form.errors as Record<string, string | undefined>}
            />
            <div className="flex flex-wrap gap-3">
                <Button type="submit" className="h-12 px-6 text-base" disabled={form.processing}>
                    {form.processing ? 'Sending…' : 'Send to the company'}
                </Button>
                <Button type="button" variant="ghost" className="h-12 px-5 text-base" onClick={onClose}>
                    Cancel
                </Button>
            </div>
        </form>
    );
}

export function MovedFees({ days }: { days: number }) {
    return (
        <p className="max-w-[70ch]">
            You asked for another date {plural(days, 'day')} before your first trip. Cancelling costs at least as much
            as it did on that day.
        </p>
    );
}

interface GuestRowProps {
    guest: MyGuest;
    canChange: boolean;
    /** What to say about the price, when it isn't one for each guest. */
    priceText?: string;
}

function GuestRow({ guest, canChange, priceText }: GuestRowProps) {
    const isGone = guest.state === 'cancelled';
    const missing = [
        !guest.birthday && 'birthday',
        !guest.nationality && 'nationality',
        guest.is_lead && !guest.contact_number && 'contact number',
        guest.is_lead && !guest.address && 'address',
    ].filter(Boolean);
    const details = [
        guest.birthday && `Born ${formatDate(`${guest.birthday}T12:00:00Z`)}`,
        guest.nationality && countryName(guest.nationality),
        guest.email,
        guest.contact_number,
        guest.whatsapp_number && `WhatsApp ${guest.whatsapp_number}`,
        guest.address,
    ].filter(Boolean);

    return (
        <li className="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 py-4">
            <div className="grid min-w-0 flex-1 basis-60 gap-1">
                <p className="flex flex-wrap items-baseline gap-x-3 text-lg">
                    <span className="font-bold break-words">{guest.name}</span>
                    {guest.is_lead && <span className="text-sm">Lead guest</span>}
                    {isGone && <span className="text-sm">Cancelled</span>}
                </p>
                <p className="tabular-nums">
                    {isGone
                        ? `Cancellation fee ${formatPesos(guest.cancellation_fee_centavos ?? 0)}`
                        : (priceText ??
                          `${rateName(guest.rate_name)}, ${formatPesos(guest.price_centavos - guest.discount_centavos)}`)}
                </p>
                {!isGone && <ExtrasLine extras={guest.extras} />}
                {!isGone && details.length > 0 && (
                    <p className="break-words text-muted-foreground">{details.join(', ')}</p>
                )}
                {!isGone && canChange && missing.length > 0 && (
                    <p className="font-medium">Please add: {missing.join(', ')}</p>
                )}
            </div>
            {!isGone && canChange && (
                <Button asChild variant="outline" className="h-11">
                    <Link href={`/my-booking/guests/${guest.id}/edit`}>Edit {guest.name}</Link>
                </Button>
            )}
        </li>
    );
}

function TripDetails({ details, departsOn }: { details: Everything; departsOn: string }) {
    const form = useForm({
        emergency_contact_name: details.emergency_contact_name ?? '',
        emergency_contact_number: details.emergency_contact_number ?? '',
        guest_request: details.guest_request ?? '',
        pickup_place: details.ride ? '' : (details.pickup?.place ?? ''),
        pickup_address: details.ride?.pickup_address ?? '',
        dropoff_address: details.ride?.dropoff_address ?? '',
        flight_number: details.ride?.flight_number ?? '',
    });
    const { data, setData, errors } = form;

    return (
        <section aria-labelledby="emergency" className="grid gap-4">
            <h2 id="emergency" className="text-2xl font-bold tracking-tight">
                {details.ride
                    ? 'Pick-up, drop-off and requests'
                    : details.pickups.length > 0
                      ? 'Emergency contact, pick-up and requests'
                      : 'Emergency contact and requests'}
            </h2>
            {details.can_change ? (
                <form
                    className="grid gap-5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put('/my-booking', { preserveScroll: true, onError: focusFirstError });
                    }}
                >
                    {details.ride ? (
                        <RideDetailsFields
                            data={data}
                            onChange={(changes) => setData({ ...data, ...changes })}
                            errors={errors}
                            byHours={details.ride.dropoff_address === null}
                        />
                    ) : (
                        <>
                            <p className="max-w-prose text-muted-foreground">
                                Someone we can call who isn't on the trip.
                            </p>
                            <Pair>
                                <Field id="emergency_contact_name" label="Name" error={errors.emergency_contact_name}>
                                    <Input
                                        id="emergency_contact_name"
                                        className="h-11 text-base"
                                        required
                                        maxLength={150}
                                        autoComplete="off"
                                        aria-invalid={errors.emergency_contact_name ? true : undefined}
                                        value={data.emergency_contact_name}
                                        onChange={(event) => setData('emergency_contact_name', event.target.value)}
                                    />
                                </Field>
                                <Field
                                    id="emergency_contact_number"
                                    label="Contact number"
                                    hint="With the country code, such as +63 917 555 0101."
                                    error={errors.emergency_contact_number}
                                >
                                    <Input
                                        id="emergency_contact_number"
                                        type="tel"
                                        className="h-11 text-base"
                                        required
                                        maxLength={40}
                                        autoComplete="off"
                                        aria-invalid={errors.emergency_contact_number ? true : undefined}
                                        value={data.emergency_contact_number}
                                        onChange={(event) => setData('emergency_contact_number', event.target.value)}
                                    />
                                </Field>
                            </Pair>
                            <PickupChoice
                                pickups={details.pickups}
                                current={details.pickup}
                                departsOn={departsOn}
                                value={data.pickup_place}
                                onChange={(place) => setData('pickup_place', place)}
                                error={errors.pickup_place}
                            />
                        </>
                    )}
                    <GuestRequest
                        value={data.guest_request}
                        onChange={(text) => setData('guest_request', text)}
                        error={errors.guest_request}
                        hint={
                            details.ride ? 'Such as a child seat or large bags. The driver reads this too.' : undefined
                        }
                        className="min-h-28 text-base"
                    />
                    <Button type="submit" variant="outline" className="h-11 w-fit text-base" disabled={form.processing}>
                        Save
                    </Button>
                </form>
            ) : (
                <>
                    {!details.ride && (
                        <p>
                            {[details.emergency_contact_name, details.emergency_contact_number]
                                .filter(Boolean)
                                .join(', ') || 'Nobody yet.'}
                        </p>
                    )}
                    {!details.ride && details.pickup && <p>Pick-up: {pickupText(details.pickup, departsOn)}</p>}
                    {details.guest_request && (
                        <p className="max-w-prose break-words whitespace-pre-wrap">{details.guest_request}</p>
                    )}
                </>
            )}
        </section>
    );
}

/** What waits for an answer, or the ways to change the trip itself. */
function ChangeTrip({ details }: { details: Everything }) {
    const { answer_url, moving, cancelling, can_change, can_move } = details;

    if (answer_url) {
        return (
            <Panel title="We have a question for you">
                <p>Your trip can't go as planned. Tell us what suits you best.</p>
                <Button asChild className="h-12 text-base">
                    <a href={answer_url}>Give my answer</a>
                </Button>
            </Panel>
        );
    }

    if (moving) {
        return (
            <Panel title="You asked for another date">
                <p>
                    {formatDays(moving.departs_on, moving.departs_on)},{' '}
                    {formatTime(moving.departure_time, moving.time_zone)}, for {formatPesos(moving.total_centavos)} in
                    all. We email you when we have an answer. Until then your booking stays as it is.
                </p>
                <Withdraw href="/my-booking/move" />
            </Panel>
        );
    }

    if (cancelling) {
        return (
            <Panel title="You asked to cancel">
                <p>
                    {cancelling.is_everyone ? 'The whole booking' : cancelling.guests.join(', ')}, asked on{' '}
                    {formatDay(cancelling.asked_on)}. The fee is {formatPesos(cancelling.fee_centavos)}, however long
                    our answer takes. We email you when it is done.
                </p>
                <Withdraw href="/my-booking/cancellation" />
            </Panel>
        );
    }

    return can_change ? (
        <Panel title={`Change your ${details.ride ? 'ride' : 'trip'}`}>
            {details.ride && (
                <p>
                    For another day, time or name,{' '}
                    <a href="#contact" className="font-medium underline underline-offset-4">
                        contact us
                    </a>
                    .
                </p>
            )}
            {can_move && (
                <Button asChild variant="outline" className="h-12 bg-white text-base">
                    <Link href="/my-booking/move/create">Ask for another date</Link>
                </Button>
            )}
            <Button asChild variant="outline" className="h-12 bg-white text-base">
                <Link href="/my-booking/cancellation/create">
                    {details.ride ? 'Cancel the ride' : 'Cancel guests or the booking'}
                </Link>
            </Button>
        </Panel>
    ) : null;
}

function Withdraw({ href }: { href: string }) {
    return (
        <Button
            variant="outline"
            className="h-12 bg-white text-base"
            onClick={() => router.delete(href, { preserveScroll: true })}
        >
            Take back my request
        </Button>
    );
}

function Panel({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section aria-labelledby="change" className="grid gap-4 rounded-3xl bg-(--brand-panel) p-6">
            <h2 id="change" className="text-2xl font-bold tracking-tight">
                {title}
            </h2>
            {children}
        </section>
    );
}
