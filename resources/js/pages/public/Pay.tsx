import { useForm } from '@inertiajs/react';
import { Check } from 'lucide-react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { type Online, PayOnline, SendMoney } from '@/components/pay-forms';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { VoucherCodeInput } from '@/components/voucher-card';
import { formatDateTime, formatDay, formatPesos, formatPrice } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { MyTrip } from '@/pages/public/MyBooking';
import type { Money, PaymentStatus, PaymentWay, SeatState } from '@/types';

interface Sent {
    id: number;
    is_refund: boolean;
    status: PaymentStatus;
    way: string;
    amount_centavos: number;
    paid_on: string;
    refusal_reason: string | null;
}

interface Props {
    /** The signed address of this page, which also takes the receipt. */
    action: string;
    reference: string;
    state: SeatState;
    held_until: string | null;
    trip: MyTrip;
    money: Money;
    payments: Sent[];
    online: Online | null;
    ways: PaymentWay[];
    /** The signed address that takes the code of a gift voucher. Empty while nobody has one. */
    voucher_action: string | null;
    today: string;
}

export default function Pay({
    action,
    reference,
    state,
    held_until,
    trip,
    money,
    payments,
    online,
    ways,
    voucher_action,
    today,
}: Props) {
    const [paysMore, setPaysMore] = useState(false);
    const [transfers, setTransfers] = useState(false);
    const isGone = state === 'cancelled' || trip.status === 'cancelled';
    const asked = money.due_now_centavos > 0 ? money.due_now_centavos : money.left_centavos;
    const isChecking = money.waiting_centavos > 0 && money.waiting_centavos >= asked;
    // What they sent already counts here, although we still have to check it...
    const left = Math.max(money.left_centavos - money.waiting_centavos, 0);
    const toPay = isChecking ? left : asked - money.waiting_centavos;
    const isOpen = !isGone && left > 0;
    const showsForm = isOpen && (!isChecking || paysMore);
    const paysOnline = online !== null && toPay >= online.least_centavos;

    return (
        <SitePage title={title()} intro={`${trip.title}, ${formatDay(trip.departs_on)}. Booking ${reference}.`}>
            <div className="mx-auto grid max-w-7xl gap-12 px-5 pt-10 text-lg sm:px-8 lg:grid-cols-[minmax(0,42rem)_22rem] lg:justify-between lg:gap-16">
                <div className="grid min-w-0 content-start gap-10">
                    {next() && <p className="max-w-prose">{next()}</p>}
                    {showsForm && paysOnline && <PayOnline online={online} amount={toPay} left={left} />}
                    {showsForm && paysOnline && ways.length > 0 && !transfers && (
                        <Button
                            variant="outline"
                            className="h-12 w-fit px-5 text-base"
                            onClick={() => setTransfers(true)}
                        >
                            Send the money yourself instead
                        </Button>
                    )}
                    {showsForm && ways.length > 0 && (!paysOnline || transfers) && (
                        // The form starts again after each receipt...
                        <SendMoney
                            key={payments.length}
                            action={action}
                            reference={reference}
                            ways={ways}
                            today={today}
                            amount={toPay}
                            left={left}
                        />
                    )}
                    {showsForm && voucher_action && <UseVoucher action={voucher_action} />}
                    {isOpen && isChecking && !paysMore && (ways.length > 0 || paysOnline) && (
                        <Button
                            variant="outline"
                            className="h-12 w-fit px-5 text-base"
                            onClick={() => setPaysMore(true)}
                        >
                            Pay the rest now
                        </Button>
                    )}
                </div>
                <aside
                    aria-label="Your payments"
                    className="grid content-start gap-5 self-start rounded-3xl bg-(--brand-panel) p-6 text-base"
                >
                    <dl className="grid gap-2 tabular-nums">
                        <Row label="In all" amount={money.owed_centavos} />
                        <Row label="Paid" amount={money.paid_centavos} />
                        {money.waiting_centavos > 0 && <Row label="We are checking" amount={money.waiting_centavos} />}
                        <div className="flex items-baseline justify-between gap-4 border-t pt-2 font-bold">
                            <dt>Left to pay</dt>
                            <dd>{formatPesos(left)}</dd>
                        </div>
                    </dl>
                    {payments.length > 0 && (
                        <ul className="grid gap-3 border-t pt-4">
                            {payments.map((payment) => (
                                <li key={payment.id}>
                                    <p>
                                        <strong className="font-bold tabular-nums">
                                            {formatPesos(payment.amount_centavos)}
                                        </strong>{' '}
                                        {payment.is_refund ? 'sent back to you' : 'by'}{' '}
                                        {payment.is_refund ? `by ${payment.way}` : payment.way},{' '}
                                        {formatDay(payment.paid_on)}
                                    </p>
                                    {!payment.is_refund && <p className="flex items-start gap-2">{answer(payment)}</p>}
                                </li>
                            ))}
                        </ul>
                    )}
                </aside>
            </div>
        </SitePage>
    );

    function title(): string {
        if (isGone) {
            return 'Nothing to pay';
        }

        if (money.left_centavos <= 0) {
            return 'Everything is paid';
        }

        return isChecking && !paysMore ? 'We’re checking your payment' : `Pay ${formatPrice(toPay)}`;
    }

    function next(): string | null {
        if (isGone) {
            return 'This booking is cancelled. Contact us if you paid something already.';
        }

        if (money.left_centavos <= 0) {
            return 'Thank you! See you on the trip.';
        }

        if (isChecking && !paysMore) {
            return 'You don’t have to do anything. We email you as soon as we see the money.';
        }

        if (ways.length === 0 && !paysOnline && !voucher_action) {
            return 'Contact us, and we tell you how to pay.';
        }

        if (state === 'expired') {
            return 'We no longer hold your booking. Contact us before you pay, so we can see whether it is still free.';
        }

        if (state === 'held' && held_until && !isChecking) {
            return `Pay by ${formatDateTime(held_until)} to keep your booking.${
                asked < money.left_centavos
                    ? ` The rest, ${formatPesos(money.left_centavos - asked)}, is due ${restDay()}.`
                    : ''
            }`;
        }

        return money.due_now_centavos > 0 ? null : `It is due ${restDay()}. You can pay earlier.`;
    }

    function restDay(): string {
        return money.due_on >= trip.departs_on ? 'when you check in' : `by ${formatDay(money.due_on)}`;
    }
}

/** A code pays at once, without anyone checking it. */
function UseVoucher({ action }: { action: string }) {
    const form = useForm({ code: '' });
    const { errors } = form;

    return (
        <form
            className="grid gap-4 border-t pt-8"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action, { onError: focusFirstError });
            }}
        >
            <h2 className="text-2xl font-bold tracking-tight">Have a gift voucher?</h2>
            <Field
                id="code"
                label="Code on the voucher"
                hint="It pays as much as it can. What is left on it stays yours for another trip."
                error={errors.code}
            >
                <VoucherCodeInput
                    id="code"
                    required
                    aria-invalid={errors.code ? true : undefined}
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value)}
                />
            </Field>
            <Button type="submit" variant="outline" className="h-12 w-fit px-5 text-base" disabled={form.processing}>
                {form.processing ? 'One moment…' : 'Use this voucher'}
            </Button>
        </form>
    );
}

function answer({ status, refusal_reason }: Sent) {
    if (status === 'accepted') {
        return (
            <>
                <Check aria-hidden className="mt-1 size-4 shrink-0" /> We have it
            </>
        );
    }

    return status === 'waiting' ? 'We are checking it' : `We couldn’t find it. ${refusal_reason ?? ''}`;
}

function Row({ label, amount }: { label: string; amount: number }) {
    return (
        <div className="flex items-baseline justify-between gap-4">
            <dt>{label}</dt>
            <dd>{formatPesos(amount)}</dd>
        </div>
    );
}
