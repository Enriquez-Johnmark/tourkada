import { Link, router, useForm, usePage } from '@inertiajs/react';
import { CircleCheck } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { DisputeStatus } from '@/components/dispute-status';
import { Field, FieldError } from '@/components/field';
import { MoneyInput } from '@/components/money-input';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos } from '@/lib/format';
import { usePollWhileVisible } from '@/lib/poll';
import type { PaidFor, PaymentDispute, SharedProps } from '@/types';

interface Account {
    id: number;
    provider: string;
    matched_at: string | null;
    problem: string | null;
    /** It has a way to ask, and refuses to answer. */
    hides_disputes: boolean;
    /** Whether the provider has a way to ask about disputes. */
    tells_disputes: boolean;
}

interface Difference {
    id: number;
    provider: string;
    /** What to look for at the provider. */
    number: string;
    amount_centavos: number;
    difference: { returned: { amount_centavos: number; is_lost: boolean } } | 'returned_some' | 'missing';
    /** What is written down for this booking so far, in any way. */
    refunds: { id: number; way: string; amount_centavos: number; paid_on: string }[];
    subject: PaidFor;
}

interface Props {
    is_running: boolean;
    accounts: Account[];
    differences: Difference[];
    disputes: PaymentDispute[];
}

export default function Online({ is_running, accounts, differences, disputes }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const [asking, setAsking] = useState(false);
    const silent = accounts.filter((account) => !account.tells_disputes);

    return (
        <PortalLayout
            title="Online payments"
            back={{ href: '/payments', label: 'payments' }}
            actions={
                accounts.length > 0 && (
                    <Button
                        type="button"
                        variant="outline"
                        disabled={asking || is_running}
                        onClick={() =>
                            router.post(
                                '/payments/online',
                                {},
                                {
                                    preserveScroll: true,
                                    onStart: () => setAsking(true),
                                    onFinish: () => setAsking(false),
                                },
                            )
                        }
                    >
                        {is_running ? 'Checking…' : 'Check now'}
                    </Button>
                )
            }
        >
            {is_running && <Follow />}
            <FieldError message={errors.status ?? errors.amount_centavos} />
            <div className="grid gap-2" role="status">
                {accounts.length === 0 && (
                    <p className="max-w-prose">
                        No account is connected now, so there is nothing to compare. What we know from before stays
                        here.
                    </p>
                )}
                {accounts.map((account) => (
                    <Standing key={account.id} account={account} isFine={differences.length === 0} />
                ))}
            </div>
            {differences.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="text-lg font-semibold">To look at</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {differences.map((one) => (
                            <Row key={one.id} one={one} />
                        ))}
                    </ul>
                </section>
            )}
            {accounts.length + disputes.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="text-lg font-semibold">Card disputes</h2>
                    {accounts.map(
                        (account) =>
                            account.hides_disputes && (
                                <p key={account.id} className="max-w-prose">
                                    {account.provider} doesn't let us see your disputes yet. Watch for its emails, and
                                    look in your account there.
                                </p>
                            ),
                    )}
                    {silent.map((account) => (
                        <p key={account.id} className="max-w-prose">
                            {account.provider} doesn't tell us about disputes. Watch for its emails, and look in your
                            account there.
                        </p>
                    ))}
                    {disputes.length > 0 ? (
                        <ul className="divide-y rounded-lg border bg-card">
                            {disputes.map((dispute) => (
                                <DisputeRow key={dispute.id} dispute={dispute} />
                            ))}
                        </ul>
                    ) : (
                        accounts.some((account) => account.tells_disputes && !account.hides_disputes) && (
                            <p className="max-w-prose text-muted-foreground">
                                None. When a guest asks their bank to take back a card payment, it appears here and we
                                email you.
                            </p>
                        )
                    )}
                </section>
            )}
        </PortalLayout>
    );
}

/** Reads the page again until the check is done. */
function Follow() {
    usePollWhileVisible(3, ['is_running', 'accounts', 'differences', 'disputes']);

    return null;
}

function Standing({ account, isFine }: { account: Account; isFine: boolean }) {
    const { provider, matched_at, problem } = account;

    if (matched_at === null) {
        return (
            <p className="max-w-prose">
                We compare your payments with {provider} every day. The first check is before tomorrow morning.
            </p>
        );
    }

    if (problem) {
        return (
            <p className="max-w-prose">
                <span className="font-medium">The last check with {provider} didn't work.</span> {problem} We tried on{' '}
                {formatDateTime(matched_at)}, and try again every day.
            </p>
        );
    }

    return (
        <p className="flex max-w-prose items-start gap-2">
            {isFine && <CircleCheck aria-hidden="true" className="mt-0.5 size-4 shrink-0 text-primary" />}
            <span>
                {isFine && <span className="font-medium">Everything matches with {provider}. </span>}
                Last checked {formatDateTime(matched_at)}
                {!isFine && ` with ${provider}`}.
            </span>
        </p>
    );
}

function Row({ one }: { one: Difference }) {
    const { difference, provider, subject } = one;
    const [text, detail] = said(one);

    return (
        <li className="grid gap-3 px-4 py-4 text-sm">
            <div className="grid gap-1">
                <p className="text-base font-medium">{text}</p>
                <p>
                    <About subject={subject} />
                </p>
                <p className="max-w-prose">{detail}</p>
                {one.refunds.length > 0 && (
                    <p className="max-w-prose">
                        Refunds written down for this booking:{' '}
                        {one.refunds
                            .map(
                                (refund) =>
                                    `${formatPesos(refund.amount_centavos)} by ${refund.way} on ${formatDay(refund.paid_on)}`,
                            )
                            .join(', ')}
                        . If one of them is this money, choose Leave it.
                    </p>
                )}
                <p className="break-all text-muted-foreground">
                    {provider}'s number: {one.number}
                </p>
            </div>
            <div className="flex flex-wrap items-end gap-2">
                {subject.kind === 'voucher' && difference !== 'missing' ? (
                    <Button asChild>
                        <Link href={subject.href}>Open the voucher</Link>
                    </Button>
                ) : (
                    difference !== 'missing' && <WriteDown one={one} />
                )}
                <ReasonButton
                    label="Leave it"
                    name={`${subject.reference}, ${one.number}`}
                    title="Leave it as it is?"
                    description="It goes off this list, and nothing in the booking changes."
                    hint="Such as: written down already as cash"
                    keep="Keep it here"
                    href={`/online-payments/${one.id}/exemption`}
                    isSafe
                />
            </div>
        </li>
    );
}

/** What happened, and what it means. */
function said({ difference, provider, amount_centavos, subject }: Difference): [ReactNode, ReactNode] {
    const paid = formatPesos(amount_centavos);

    if (difference === 'missing') {
        return [
            `${provider} doesn't have this payment of ${paid}`,
            `We counted it, so look for it in your account at ${provider}. If it isn't there, ask them.`,
        ];
    }

    if (difference === 'returned_some') {
        return [
            `Money of this payment of ${paid} went back`,
            `${provider} doesn't tell us how much. Look in your account there${subject.kind === 'booking' ? ', and type it here' : ''}.`,
        ];
    }

    const { amount_centavos: returned, is_lost } = difference.returned;

    return is_lost
        ? [
              `The guest's bank took ${formatPesos(returned)} back`,
              'You lost a dispute about this payment. Write it down, so the booking is right. The guest gets no email.',
          ]
        : [
              `${formatPesos(returned)} went back to the guest`,
              `Someone gave it back at ${provider}, and it isn't written down here yet.`,
          ];
}

function WriteDown({ one }: { one: Difference }) {
    const { difference } = one;
    const known = typeof difference === 'object' ? difference.returned.amount_centavos : null;
    const form = useForm<{ amount_centavos: number | null }>({ amount_centavos: null });
    form.transform((data) => ({ amount_centavos: known ?? data.amount_centavos }));
    const id = `amount-${one.id}`;

    return (
        <form
            className="flex flex-wrap items-end gap-2"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/online-payments/${one.id}/refund`, { preserveScroll: true });
            }}
        >
            {known === null && (
                <Field id={id} label="How much went back" error={form.errors.amount_centavos}>
                    <MoneyInput
                        id={id}
                        required
                        className="w-40"
                        centavos={form.data.amount_centavos}
                        onCentavosChange={(centavos) => form.setData('amount_centavos', centavos)}
                    />
                </Field>
            )}
            <Button type="submit" disabled={form.processing} aria-label={`Write it down: ${one.subject.reference}`}>
                Write it down
            </Button>
        </form>
    );
}

function DisputeRow({ dispute }: { dispute: PaymentDispute }) {
    return (
        <li className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm">
            <div className="grid gap-0.5">
                <Link
                    href={`/payments/disputes/${dispute.id}`}
                    className="w-fit text-base font-medium underline underline-offset-4"
                >
                    {formatPesos(dispute.amount_centavos)}, {dispute.subject.name ?? dispute.subject.reference}
                </Link>
                {dispute.reason && <p>{dispute.reason}</p>}
                <p className={dispute.status === 'needs_answer' ? 'font-medium' : 'text-muted-foreground'}>
                    {dispute.status === 'needs_answer' && dispute.answer_by
                        ? `Answer before ${formatDateTime(dispute.answer_by)}`
                        : `Since ${formatDateTime(dispute.opened_at)}`}
                </p>
            </div>
            <DisputeStatus status={dispute.status} />
        </li>
    );
}

function About({ subject }: { subject: PaidFor }) {
    return (
        <>
            {subject.kind === 'voucher' && 'Gift voucher '}
            <Link href={subject.href} className="underline underline-offset-4">
                {subject.name ?? subject.reference}
            </Link>
            {subject.name && `, ${subject.reference}`}
        </>
    );
}
