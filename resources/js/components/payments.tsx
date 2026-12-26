import { Link, useForm } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import { CopyLink } from '@/components/copy-link';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { Notice } from '@/components/notice';
import { RadioChoice } from '@/components/choice';
import { ReasonButton } from '@/components/reason-button';
import { VoucherCodeInput } from '@/components/voucher-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatDateTime, formatDay, formatPesos } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Money, OnlineRefund, Payment } from '@/types';

export interface BookingMoney {
    money: Money;
    downpayment_centavos: number;
    lines: Payment[];
    /** What the office can choose from, with Cash first. */
    ways: string[];
    /** Where the guest sees how to pay. */
    link: string | null;
    today: string;
    /** What can go back through the provider that took it. */
    online_refund: { most_centavos: number; provider: string } | null;
    leaving: OnlineRefund[];
    /** The provider's records say something else about an online payment. */
    is_off: boolean;
    /** Whether anyone has a gift voucher to pay with. */
    takes_vouchers: boolean;
    /** What can go back onto the gift vouchers that paid. */
    voucher_refund_centavos: number;
    /** What can go back in any other way. */
    refund_centavos: number;
}

/** One payment, with the receipt to compare and the two answers while it waits. */
export function PaymentRow({ payment, children }: { payment: Payment; children?: ReactNode }) {
    const isWaiting = payment.status === 'waiting';
    const amount = formatPesos(payment.amount_centavos);

    return (
        <li className="flex flex-wrap items-start gap-x-4 gap-y-3 px-4 py-3 text-sm">
            {payment.has_proof && (
                <a
                    href={`/payments/${payment.id}/proof`}
                    target="_blank"
                    rel="noreferrer"
                    className="shrink-0 rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                >
                    <img
                        src={`/payments/${payment.id}/proof`}
                        alt={`Receipt for ${amount}. Open it large.`}
                        loading="lazy"
                        className={isWaiting ? 'h-40 w-28 rounded-md border object-cover object-top' : 'hidden'}
                    />
                    {!isWaiting && <span className="flex min-h-11 items-center underline">Receipt</span>}
                </a>
            )}
            <div className="grid min-w-0 flex-1 basis-56 gap-1">
                <p className="flex flex-wrap items-center gap-2">
                    <strong className="text-base font-semibold tabular-nums">
                        {payment.kind === 'refund' && 'Given back: '}
                        {amount}
                    </strong>
                    {payment.status === 'refused' && <Badge variant="outline">Refused</Badge>}
                </p>
                <p className="break-words">
                    {payment.way} on {formatDay(payment.paid_on)}
                    {payment.reference && (
                        <>
                            . Number <span className="font-medium tabular-nums">{payment.reference}</span>
                        </>
                    )}
                </p>
                {children}
                {payment.refusal_reason && <p className="break-words">Reason: {payment.refusal_reason}</p>}
                {payment.checked_by && (
                    <p className="text-muted-foreground">
                        {payment.status === 'refused' ? 'Refused' : 'Checked'} by {payment.checked_by}
                    </p>
                )}
                {!payment.checked_by && payment.added_by && (
                    <p className="text-muted-foreground">Added by {payment.added_by}</p>
                )}
            </div>
            {isWaiting && (
                <div className="flex gap-2">
                    <ConfirmButton
                        label="Accept"
                        variant="default"
                        title={`Is ${amount} in your ${payment.way} account?`}
                        description="Look in the account itself, because a receipt can be faked. Accepting counts the money and can't be undone."
                        href={`/payments/${payment.id}/acceptance`}
                    />
                    <ReasonButton
                        label="Refuse"
                        name={amount}
                        title="Refuse this payment?"
                        description="The guest gets an email with your reason, and can send it again."
                        hint="For example: No payment with this number arrived."
                        keep="Go back"
                        href={`/payments/${payment.id}/refusal`}
                    />
                </div>
            )}
        </li>
    );
}

interface PaymentsProps {
    bookingId: number;
    payments: BookingMoney;
    receiptUrl: string | null;
}

/** What is paid, what is left and every payment of a booking. */
export function BookingPayments({ bookingId, payments, receiptUrl }: PaymentsProps) {
    const { money, lines, link, leaving } = payments;
    const [adding, setAdding] = useState<'payments' | 'refunds' | null>(null);

    return (
        <section aria-labelledby="payments" className="grid gap-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="grid gap-0.5">
                    <h2 id="payments" className="text-lg font-semibold tracking-tight">
                        Payments
                    </h2>
                    <p className="max-w-prose tabular-nums">{standing(money)}</p>
                </div>
                {adding === null && (
                    <div className="flex flex-wrap gap-2">
                        <Button type="button" variant="outline" onClick={() => setAdding('payments')}>
                            Add a payment
                        </Button>
                        {payments.refund_centavos + payments.voucher_refund_centavos > 0 && (
                            <Button type="button" variant="outline" onClick={() => setAdding('refunds')}>
                                Add a refund
                            </Button>
                        )}
                    </div>
                )}
            </div>
            {adding && (
                <AddMoney
                    // Money can move while the form is open, such as with a voucher...
                    key={`${adding}${money.paid_centavos}`}
                    kind={adding}
                    bookingId={bookingId}
                    payments={payments}
                    onClose={() => setAdding(null)}
                />
            )}
            {leaving.length > 0 && (
                <ul className="grid gap-2">
                    {leaving.map((refund) => (
                        <Leaving key={refund.id} refund={refund} />
                    ))}
                </ul>
            )}
            {payments.is_off && (
                <Notice>
                    An online payment here doesn't match what the provider says.{' '}
                    <Link href="/payments/online" className="font-medium underline underline-offset-4">
                        Look at it
                    </Link>
                </Notice>
            )}
            {lines.length > 0 && (
                <ul className="divide-y rounded-lg border bg-card">
                    {lines.map((payment) => (
                        <PaymentRow key={payment.id} payment={payment} />
                    ))}
                </ul>
            )}
            {receiptUrl && (
                <p className="text-sm">
                    <a href={receiptUrl} className="underline underline-offset-4">
                        See the payment receipt
                    </a>
                </p>
            )}
            {link && (
                <div className="grid gap-2">
                    <p className="text-sm text-muted-foreground">
                        The guest's emails have this link to pay. Send it yourself in a chat too, only to them.{' '}
                        <a href={link} className="text-foreground underline underline-offset-4">
                            See what the guest sees
                        </a>
                    </p>
                    <CopyLink link={link} label="Link to pay" />
                </div>
            )}
        </section>
    );
}

/** A refund that the provider hasn't finished. */
function Leaving({ refund }: { refund: OnlineRefund }) {
    const amount = formatPesos(refund.amount_centavos);

    return refund.status === 'failed' ? (
        <li className="rounded-lg border border-destructive px-4 py-3 text-sm">
            <p className="font-medium">
                {amount} didn't go back on {formatDateTime(refund.created_at)}.
            </p>
            <p className="break-words">{refund.problem}</p>
        </li>
    ) : (
        <li className="rounded-lg border bg-card px-4 py-3 text-sm">
            <p className="font-medium">{amount} is on its way back.</p>
            <p>The guest gets an email when it has left. {refund.asked_by} sent it.</p>
        </li>
    );
}

/** Where the booking stands, as someone would say it. */
function standing({ paid_centavos, left_centavos, due_now_centavos, due_on }: Money): string {
    const paid = paid_centavos > 0 ? `${formatPesos(paid_centavos)} paid.` : 'Nothing paid yet.';

    if (left_centavos === 0) {
        return paid_centavos > 0 ? `Everything is paid: ${formatPesos(paid_centavos)}.` : 'Nothing to pay.';
    }

    if (left_centavos < 0) {
        return `${paid} Give ${formatPesos(-left_centavos)} back to the guests.`;
    }

    if (due_now_centavos === 0) {
        return `${paid} ${formatPesos(left_centavos)} is left, due by ${formatDay(due_on)}.`;
    }

    return due_now_centavos === left_centavos
        ? `${paid} ${formatPesos(left_centavos)} is due now.`
        : `${paid} ${formatPesos(due_now_centavos)} is due now, and ${formatPesos(left_centavos - due_now_centavos)} by ${formatDay(due_on)}.`;
}

interface AddProps {
    kind: 'payments' | 'refunds';
    bookingId: number;
    payments: BookingMoney;
    onClose: () => void;
}

/** The ways that money moves. Each is an address of its own under the booking. */
type Route = 'payments' | 'voucher-payments' | 'refunds' | 'online-refunds' | 'voucher-refunds';

interface RouteChoice {
    path: Route;
    title: string;
    text: string;
    submit: string;
    /** What the form starts with. */
    most?: number;
}

function routesOf(kind: AddProps['kind'], payments: BookingMoney): RouteChoice[] {
    const { online_refund, voucher_refund_centavos, refund_centavos, takes_vouchers } = payments;
    const payment: RouteChoice = {
        path: 'payments',
        title: 'Money you already have',
        text: 'Cash, or money in your account. The guest gets an email about it.',
        submit: 'Save payment',
    };

    if (kind === 'payments') {
        return takes_vouchers
            ? [
                  payment,
                  {
                      path: 'voucher-payments',
                      title: 'A gift voucher',
                      text: 'Type its code. It pays as much as it can, and keeps the rest.',
                      submit: 'Use this voucher',
                  },
              ]
            : [payment];
    }

    return [
        ...(online_refund
            ? [
                  {
                      path: 'online-refunds' as const,
                      title: `Send it back with ${online_refund.provider}`,
                      text: `It goes back the way they paid, up to ${formatPesos(online_refund.most_centavos)} at once.`,
                      submit: 'Send the money back',
                      most: online_refund.most_centavos,
                  },
              ]
            : []),
        ...(voucher_refund_centavos > 0
            ? [
                  {
                      path: 'voucher-refunds' as const,
                      title: 'Put it back on the gift voucher',
                      text: `Up to ${formatPesos(voucher_refund_centavos)}. They can use it for another trip.`,
                      submit: 'Put it back',
                      most: voucher_refund_centavos,
                  },
              ]
            : []),
        ...(refund_centavos > 0
            ? [
                  {
                      path: 'refunds' as const,
                      title: 'I sent it back myself',
                      text: 'By bank or e-wallet, or in cash. Send it first, then write it down here.',
                      submit: 'Save refund',
                      most: refund_centavos,
                  },
              ]
            : []),
    ];
}

function AddMoney({ kind, bookingId, payments, onClose }: AddProps) {
    const { money, ways, today } = payments;
    const isRefund = kind === 'refunds';
    const routes = routesOf(kind, payments);
    const [path, setPath] = useState(routes[0].path);
    const route = routes.find((choice) => choice.path === path) ?? routes[0];
    const isByHand = path === 'payments' || path === 'refunds';
    const expected = isRefund
        ? Math.min(Math.max(-money.left_centavos, 0), routes[0].most ?? 0)
        : money.due_now_centavos || money.left_centavos;
    const form = useForm<{
        way: string;
        amount_centavos: number | null;
        paid_on: string;
        reference: string;
        code: string;
    }>({
        way: ways[0],
        amount_centavos: expected > 0 ? expected : null,
        paid_on: today,
        reference: '',
        code: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5 rounded-lg border bg-card p-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/bookings/${bookingId}/${path}`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            {routes.length > 1 ? (
                <div
                    role="radiogroup"
                    aria-label={isRefund ? 'How the money goes back' : 'How they pay'}
                    className="grid gap-2"
                >
                    {routes.map(({ path: choice, title, text }) => (
                        <RadioChoice
                            key={choice}
                            name="route"
                            title={title}
                            checked={choice === path}
                            onSelect={() => {
                                setPath(choice);
                                form.clearErrors();
                            }}
                        >
                            {text}
                        </RadioChoice>
                    ))}
                </div>
            ) : (
                <p className="max-w-prose text-sm">
                    {isRefund
                        ? route.path === 'refunds'
                            ? 'Send the money back yourself first. Then write it down here, and the guest gets an email.'
                            : `${route.title}. ${route.text}`
                        : 'For money you already have. The guest gets an email about it.'}
                </p>
            )}
            {path === 'voucher-payments' ? (
                <Field id="code" label="Code on the voucher" error={errors.code}>
                    <VoucherCodeInput
                        id="code"
                        required
                        className="h-11 md:h-10 md:text-[0.9375rem]"
                        aria-invalid={errors.code ? true : undefined}
                        value={data.code}
                        onChange={(event) => setData('code', event.target.value)}
                    />
                </Field>
            ) : (
                <Pair>
                    <Field id="amount_centavos" label="Amount" error={errors.amount_centavos}>
                        <MoneyInput
                            id="amount_centavos"
                            required
                            aria-invalid={errors.amount_centavos ? true : undefined}
                            centavos={data.amount_centavos}
                            onCentavosChange={(amount) => setData('amount_centavos', amount)}
                        />
                    </Field>
                    {isByHand && (
                        <>
                            <Field id="way" label={isRefund ? 'Sent by' : 'Paid by'} error={errors.way}>
                                <Select value={data.way} onValueChange={(way) => setData('way', way)}>
                                    <SelectTrigger id="way" className="w-full">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {ways.map((way) => (
                                            <SelectItem key={way} value={way}>
                                                {way}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                            </Field>
                            <Field id="paid_on" label="Day" error={errors.paid_on}>
                                <Input
                                    id="paid_on"
                                    type="date"
                                    required
                                    max={today}
                                    aria-invalid={errors.paid_on ? true : undefined}
                                    value={data.paid_on}
                                    onChange={(event) => setData('paid_on', event.target.value)}
                                />
                            </Field>
                            <Field id="reference" label="Receipt number (optional)" error={errors.reference}>
                                <Input
                                    id="reference"
                                    maxLength={60}
                                    aria-invalid={errors.reference ? true : undefined}
                                    value={data.reference}
                                    onChange={(event) => setData('reference', event.target.value)}
                                />
                            </Field>
                        </>
                    )}
                </Pair>
            )}
            <FieldError message={errors.status} />
            <div className="flex flex-wrap items-center gap-2">
                <Button type="submit" disabled={form.processing}>
                    {route.submit}
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    Cancel
                </Button>
                {path !== 'voucher-payments' && (
                    <p className="text-sm text-muted-foreground">
                        {path === 'online-refunds'
                            ? "Check it first. It can't be stopped."
                            : "Check it first. It can't be changed later."}
                    </p>
                )}
            </div>
        </form>
    );
}
