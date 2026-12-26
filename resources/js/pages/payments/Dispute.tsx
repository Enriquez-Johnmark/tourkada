import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { DisputeStatus } from '@/components/dispute-status';
import { Terms } from '@/components/terms';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos, sourceNames } from '@/lib/format';
import type { BookingSource, PaymentDispute, Terms as TermsShape } from '@/types';

interface BookingFacts {
    id: number;
    reference: string;
    source: BookingSource;
    booked_at: string;
    lead_guest: string | null;
    email: string | null;
    package: string;
    departs_on: string;
    departure_status: string;
    terms_accepted_at: string | null;
    terms: TermsShape;
    guests: {
        id: number;
        name: string | null;
        arrived_at: string | null;
        no_show_at: string | null;
        cancelled_at: string | null;
    }[];
    waivers: { id: number; guest: string | null; signed_by: string | null; signed_at: string }[];
    emails: { id: number; subject: string; recipient: string; sent_at: string | null }[];
    payments: {
        id: number;
        is_refund: boolean;
        way: string;
        amount_centavos: number;
        paid_on: string;
        reference: string | null;
    }[];
}

interface Props {
    company: string;
    dispute: PaymentDispute;
    paid_centavos: number;
    booking: BookingFacts | null;
    voucher: {
        id: number;
        reference: string;
        buyer_name: string | null;
        buyer_email: string | null;
        ordered_at: string;
        paid_on: string | null;
        used_centavos: number;
    } | null;
}

export default function Dispute({ company, dispute, paid_centavos, booking, voucher }: Props) {
    return (
        <PortalLayout
            title={`Dispute of ${formatPesos(dispute.amount_centavos)}`}
            back={{ href: '/payments/online', label: 'online payments' }}
            actions={
                <Button type="button" onClick={() => window.print()}>
                    Print the facts
                </Button>
            }
        >
            <section className="grid gap-3 rounded-lg border bg-card px-4 py-4 print:hidden">
                <DisputeStatus status={dispute.status} />
                <Now dispute={dispute} />
            </section>
            <Facts title="The payment">
                <Line label="Company">{company}</Line>
                <Line label="Paid">{formatPesos(paid_centavos)}</Line>
                <Line label="Disputed">
                    {formatPesos(dispute.amount_centavos)}, since {formatDateTime(dispute.opened_at)}
                </Line>
                <Line label="Reason">{dispute.reason}</Line>
                <Line label={`${dispute.provider}'s number of the payment`}>{dispute.number}</Line>
                <Line label={`${dispute.provider}'s number of the dispute`}>{dispute.reference}</Line>
            </Facts>
            {booking && <AboutBooking booking={booking} />}
            {voucher && (
                <Facts title="The gift voucher">
                    <Line label="Voucher">
                        <Link href={`/vouchers/${voucher.id}`} className="underline underline-offset-4">
                            {voucher.reference}
                        </Link>
                    </Line>
                    <Line label="Bought by">{voucher.buyer_name}</Line>
                    <Line label="Email">{voucher.buyer_email}</Line>
                    <Line label="Ordered">{formatDateTime(voucher.ordered_at)}</Line>
                    <Line label="Paid on">{voucher.paid_on && formatDay(voucher.paid_on)}</Line>
                    <Line label="Used so far">{formatPesos(voucher.used_centavos)}</Line>
                </Facts>
            )}
        </PortalLayout>
    );
}

/** What to do now, for someone who never had a dispute before. */
function Now({ dispute: { status, answer_by, provider, amount_centavos } }: { dispute: PaymentDispute }) {
    const amount = formatPesos(amount_centavos);

    if (status === 'under_review') {
        return <p className="max-w-prose">The bank is looking at it. We email you when it decides.</p>;
    }

    if (status === 'won') {
        return <p className="max-w-prose">{amount} stays yours. You don't have to do anything.</p>;
    }

    if (status === 'lost') {
        return (
            <p className="max-w-prose">
                The guest has {amount} back. If it isn't written down yet, it waits under{' '}
                <Link href="/payments/online" className="underline underline-offset-4">
                    Online payments
                </Link>
                .
            </p>
        );
    }

    return (
        <>
            <p className="text-base font-medium">
                {answer_by ? `Answer before ${formatDateTime(answer_by)}` : 'Answer as soon as you can'}, or you lose{' '}
                {amount}.
            </p>
            <ol className="grid max-w-prose list-decimal gap-1.5 pl-5">
                <li>Read the reason below, and talk to the guest first. It can be a mistake.</li>
                <li>Print these facts, or save them as a PDF. Take out what you don't want to share.</li>
                <li>
                    Sign in to your account at {provider}, open the dispute there and add the PDF to your answer. You
                    can't answer it from here.
                </li>
            </ol>
            <p className="max-w-prose">
                Accept a dispute there only when you want the guest to have the money. It can't be undone.
            </p>
        </>
    );
}

function AboutBooking({ booking }: { booking: BookingFacts }) {
    return (
        <>
            <Facts title="The booking">
                <Line label="Booking">
                    <Link href={`/bookings/${booking.id}`} className="underline underline-offset-4">
                        {booking.reference}
                    </Link>
                </Line>
                <Line label="Booked by">{booking.lead_guest}</Line>
                <Line label="Email">{booking.email}</Line>
                <Line label="Booked">
                    {formatDateTime(booking.booked_at)}, {sourceNames[booking.source]}
                </Line>
                <Line label="Trip">
                    {booking.package}, {formatDay(booking.departs_on)}
                    {booking.departure_status === 'cancelled' && ', which was cancelled'}
                </Line>
                <Line label="Accepted the terms">
                    {booking.terms_accepted_at && formatDateTime(booking.terms_accepted_at)}
                </Line>
            </Facts>
            <Several title="The guests" isEmpty={booking.guests.length === 0} empty="No guests.">
                {booking.guests.map((guest) => (
                    <Item key={guest.id} what={guest.name ?? 'Name not known'}>
                        {came(guest)}
                    </Item>
                ))}
            </Several>
            <Several
                title="Signed waivers"
                isEmpty={booking.waivers.length === 0}
                empty="Nobody signed a waiver on Tourkada."
            >
                {booking.waivers.map((waiver) => (
                    <Item key={waiver.id} what={waiver.guest ?? 'Name not known'}>
                        {waiver.signed_by && `Signed by ${waiver.signed_by}, `}
                        {formatDateTime(waiver.signed_at)}
                    </Item>
                ))}
            </Several>
            <Several title="Payments and refunds" isEmpty={booking.payments.length === 0} empty="Nothing written down.">
                {booking.payments.map((payment) => (
                    <Item
                        key={payment.id}
                        what={`${payment.is_refund ? 'Refund of ' : ''}${formatPesos(payment.amount_centavos)}`}
                    >
                        {payment.way}, {formatDay(payment.paid_on)}
                        {payment.reference && `, number ${payment.reference}`}
                    </Item>
                ))}
            </Several>
            <Several title="Emails that were sent" isEmpty={booking.emails.length === 0} empty="No emails were sent.">
                {booking.emails.map((email) => (
                    <Item key={email.id} what={email.subject}>
                        To {email.recipient}
                        {email.sent_at && `, ${formatDateTime(email.sent_at)}`}
                    </Item>
                ))}
            </Several>
            <section className="grid gap-3">
                <h2 className="break-after-avoid text-lg font-semibold">The terms of this booking</h2>
                <Terms terms={booking.terms} />
            </section>
        </>
    );
}

function came({ arrived_at, no_show_at, cancelled_at }: BookingFacts['guests'][number]): string {
    if (arrived_at) {
        return `Checked in ${formatDateTime(arrived_at)}`;
    }

    if (no_show_at) {
        return `Didn't come, marked ${formatDateTime(no_show_at)}`;
    }

    return cancelled_at ? `Cancelled ${formatDateTime(cancelled_at)}` : 'Not checked in';
}

function Facts({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="grid break-inside-avoid gap-3">
            <h2 className="break-after-avoid text-lg font-semibold">{title}</h2>
            <dl className="grid gap-x-8 gap-y-2 text-sm sm:grid-cols-2 print:grid-cols-2">{children}</dl>
        </section>
    );
}

function Line({ label, children }: { label: string; children: ReactNode }) {
    return (
        children && (
            <div>
                <dt className="text-muted-foreground">{label}</dt>
                <dd className="font-medium break-words">{children}</dd>
            </div>
        )
    );
}

function Several({
    title,
    isEmpty,
    empty,
    children,
}: {
    title: string;
    isEmpty: boolean;
    empty: string;
    children: ReactNode;
}) {
    return (
        <section className={cn('grid gap-3', isEmpty && 'print:hidden')}>
            <h2 className="break-after-avoid text-lg font-semibold">{title}</h2>
            {isEmpty ? (
                <p className="text-sm text-muted-foreground">{empty}</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card text-sm">{children}</ul>
            )}
        </section>
    );
}

function Item({ what, children }: { what: string; children: ReactNode }) {
    return (
        <li className="grid break-inside-avoid gap-0.5 px-4 py-2.5">
            <span className="font-medium break-words">{what}</span>
            <span className="break-words text-muted-foreground">{children}</span>
        </li>
    );
}
