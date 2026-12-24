import { router, useForm, usePage } from '@inertiajs/react';
import { Check } from 'lucide-react';
import { useState } from 'react';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatDateTime, formatDay, formatPesos, formatPrice } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { pictureTypes } from '@/lib/pictures';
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

interface Online {
    /** The signed address that opens the provider's page. */
    action: string;
    provider: string;
    methods: string[];
    least_centavos: number;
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
                        <Send
                            key={payments.length}
                            action={action}
                            reference={reference}
                            ways={ways}
                            today={today}
                            amount={toPay}
                            left={left}
                        />
                    )}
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

        if (ways.length === 0 && !paysOnline) {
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

function PayOnline({ online, amount, left }: { online: Online; amount: number; left: number }) {
    const { errors } = usePage().props;
    const [isLeaving, setLeaving] = useState(false);
    const pay = (pays_all: boolean) =>
        router.post(
            online.action,
            { pays_all },
            { onStart: () => setLeaving(true), onFinish: () => setLeaving(false) },
        );
    const methods =
        online.methods.length > 0
            ? new Intl.ListFormat('en', { type: 'disjunction' }).format(online.methods)
            : 'card or e-wallet';

    return (
        <section aria-label="Pay online" className="grid gap-4">
            <div className="flex flex-wrap gap-3">
                <Button
                    type="button"
                    className="h-14 px-7 text-base font-semibold"
                    disabled={isLeaving}
                    onClick={() => pay(false)}
                >
                    {isLeaving ? 'One moment…' : `Pay ${formatPesos(amount)} online`}
                </Button>
                {amount < left && (
                    <Button
                        type="button"
                        variant="outline"
                        className="h-14 px-7 text-base"
                        disabled={isLeaving}
                        onClick={() => pay(true)}
                    >
                        Pay all of it: {formatPesos(left)}
                    </Button>
                )}
            </div>
            <p className="max-w-prose text-base text-muted-foreground">
                {online.provider === 'Practice'
                    ? 'This only pretends, and no money moves.'
                    : `By ${methods}, on the page of ${online.provider}. We never see your card number.`}
            </p>
            <FieldError message={errors?.status} />
        </section>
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

interface SendProps {
    action: string;
    reference: string;
    ways: PaymentWay[];
    today: string;
    amount: number;
    left: number;
}

function Send({ action, reference, ways, today, amount, left }: SendProps) {
    const form = useForm<{
        way: string;
        amount_centavos: number | null;
        paid_on: string;
        reference: string;
        proof: File | null;
    }>({ way: ways[0].name, amount_centavos: amount, paid_on: today, reference: '', proof: null });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const way = ways.find((way) => way.name === data.way) ?? ways[0];

    return (
        <form
            className="grid gap-12"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action, { onError: focusFirstError });
            }}
        >
            <section aria-labelledby="send" className="grid gap-5">
                <h2 id="send" className="text-2xl font-bold tracking-tight">
                    1. Send the money
                </h2>
                {ways.length > 1 && (
                    <fieldset className="flex flex-wrap gap-2">
                        <legend className="sr-only">How do you want to pay?</legend>
                        {ways.map(({ id, name }) => (
                            <label
                                key={id}
                                className="flex min-h-12 cursor-pointer items-center rounded-pill border border-input px-5 text-base font-semibold has-checked:border-primary has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                            >
                                <input
                                    type="radio"
                                    name="way"
                                    className="sr-only"
                                    checked={data.way === name}
                                    onChange={() => setData('way', name)}
                                />
                                {name}
                            </label>
                        ))}
                    </fieldset>
                )}
                <FieldError message={errors.way} />
                <div className="grid gap-5 rounded-3xl border border-(--brand-line) p-6 sm:grid-cols-[1fr_auto]">
                    <div className="grid min-w-0 content-start gap-3">
                        <p className="font-bold">{way.name}</p>
                        {way.account_name && <p className="break-words">{way.account_name}</p>}
                        {way.account_number && (
                            <p className="flex flex-wrap items-center gap-3">
                                <span className="text-2xl font-bold break-all tabular-nums">{way.account_number}</span>
                                <Copy key={way.id} text={way.account_number} />
                            </p>
                        )}
                        {way.instructions && <p className="break-words whitespace-pre-line">{way.instructions}</p>}
                        <p className="text-base text-muted-foreground">
                            Write {reference} in the message if you can, so we find it faster.
                        </p>
                    </div>
                    {way.code && (
                        <img
                            src={`/pictures/${way.code}`}
                            alt={`QR code to pay by ${way.name}`}
                            className="max-h-72 w-full max-w-60 rounded-2xl bg-white object-contain"
                        />
                    )}
                </div>
            </section>
            <section aria-labelledby="receipt" className="grid gap-5">
                <h2 id="receipt" className="text-2xl font-bold tracking-tight">
                    2. Show us the receipt
                </h2>
                <Field
                    id="proof"
                    label="Picture of the receipt"
                    hint="A screenshot is fine. JPEG, PNG or WebP, up to 10 MB."
                    error={errors.proof}
                >
                    <Input
                        id="proof"
                        type="file"
                        accept={pictureTypes}
                        className="h-12 py-2.5 text-base"
                        aria-invalid={errors.proof ? true : undefined}
                        onChange={(event) => setData('proof', event.target.files?.[0] ?? null)}
                    />
                </Field>
                <Field id="reference" label="Or its number" error={errors.reference}>
                    <Input
                        id="reference"
                        maxLength={60}
                        autoComplete="off"
                        className="h-12 text-base"
                        aria-invalid={errors.reference ? true : undefined}
                        value={data.reference}
                        onChange={(event) => setData('reference', event.target.value)}
                    />
                </Field>
                <Pair>
                    <Field
                        id="amount_centavos"
                        label="How much you sent"
                        hint={amount < left ? `You can also pay all of it: ${formatPesos(left)}.` : undefined}
                        error={errors.amount_centavos}
                    >
                        <MoneyInput
                            id="amount_centavos"
                            required
                            className="h-12 text-base"
                            aria-invalid={errors.amount_centavos ? true : undefined}
                            centavos={data.amount_centavos}
                            onCentavosChange={(amount) => setData('amount_centavos', amount)}
                        />
                    </Field>
                    <Field id="paid_on" label="Day you sent it" error={errors.paid_on}>
                        <Input
                            id="paid_on"
                            type="date"
                            required
                            max={today}
                            className="h-12 text-base"
                            aria-invalid={errors.paid_on ? true : undefined}
                            value={data.paid_on}
                            onChange={(event) => setData('paid_on', event.target.value)}
                        />
                    </Field>
                </Pair>
                <FieldError message={errors.status} />
                <Button type="submit" className="h-14 w-fit px-7 text-base font-semibold" disabled={form.processing}>
                    {form.processing ? 'Sending…' : 'I have paid'}
                </Button>
            </section>
        </form>
    );
}

function Copy({ text }: { text: string }) {
    const [isCopied, setCopied] = useState(false);

    return (
        <Button
            type="button"
            variant="outline"
            className="h-11 px-4 text-base"
            onClick={() =>
                void navigator.clipboard.writeText(text).then(
                    () => setCopied(true),
                    // The number is on the screen, so they can still copy it by hand...
                    () => undefined,
                )
            }
        >
            <span aria-live="polite">{isCopied ? 'Copied' : 'Copy'}</span>
        </Button>
    );
}
