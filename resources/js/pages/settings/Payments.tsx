import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { newWay, PaymentWayFields } from '@/components/payment-way-fields';
import { RadioChoice } from '@/components/radio-choice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { providerNames } from '@/lib/providers';
import type { PaymentAccount, PaymentWay } from '@/types';

interface Props {
    account: PaymentAccount | null;
    ways: PaymentWay[];
    balance_due_days: number;
    refund_limit_centavos: number | null;
}

export default function Payments({ account, ways, balance_due_days, refund_limit_centavos }: Props) {
    return (
        <PortalLayout
            title="How guests pay"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <p className="max-w-prose">The money goes straight to your own account. Tourkada never holds it.</p>
            <div className="grid gap-10">
                <Section title="Online">
                    <Online account={account} />
                </Section>
                <Section title="By transfer">
                    <p className="max-w-prose text-sm text-muted-foreground">
                        Guests send you the money and show the receipt. You check it, and their seats are confirmed.
                    </p>
                    {ways.length > 0 && (
                        <ul className="divide-y rounded-lg border bg-card">
                            {ways.map((way) => (
                                <Way key={way.id} way={way} />
                            ))}
                        </ul>
                    )}
                    <AddWay isFirst={ways.length === 0} />
                </Section>
                <Section title="When the rest is due">
                    <BalanceDue days={balance_due_days} />
                </Section>
                <Section title="Who gives money back">
                    <RefundLimit limit={refund_limit_centavos} />
                </Section>
            </div>
        </PortalLayout>
    );
}

function Online({ account }: { account: PaymentAccount | null }) {
    const [isLeaving, setLeaving] = useState(false);

    if (!account) {
        return (
            <>
                <p className="max-w-prose text-sm text-muted-foreground">
                    Guests pay by card or e-wallet, and their seats are confirmed at once. You need an account at
                    PayMongo, Maya or Xendit.
                </p>
                <Button variant="outline" className="w-fit" asChild>
                    <Link href="/settings/payments/online">Set up online payments</Link>
                </Button>
            </>
        );
    }

    const name = providerNames[account.provider];

    return (
        <>
            <div className="grid gap-1 text-sm">
                <p className="flex flex-wrap items-center gap-2 font-medium">
                    {name}
                    <Badge variant={account.is_test ? 'outline' : 'secondary'}>
                        {account.is_test ? 'Test' : 'Guests can pay'}
                    </Badge>
                </p>
                {account.key_ending && (
                    <p className="text-muted-foreground">
                        {account.is_test ? 'Test key' : 'Live key'} ending in {account.key_ending}
                    </p>
                )}
                {account.provider === 'practice' && (
                    <p className="text-muted-foreground">It only pretends, and no money moves.</p>
                )}
            </div>
            {account.problem && (
                <p role="alert" className="max-w-prose text-sm text-destructive">
                    A guest couldn't pay. {account.problem}
                </p>
            )}
            {account.is_test && (
                <p className="max-w-prose text-sm">
                    {account.tried_at
                        ? 'Your test payment arrived. Enter your live keys, and guests can pay.'
                        : `Guests don't see it yet. Try a payment first: ${name} has to ask for exactly ₱100, and no real money moves.`}
                </p>
            )}
            <div className="flex flex-wrap gap-2">
                {account.is_test && (
                    <Button
                        type="button"
                        variant={account.tried_at ? 'outline' : 'default'}
                        disabled={isLeaving}
                        onClick={() =>
                            router.post(
                                '/settings/payments/online/tries',
                                {},
                                { onStart: () => setLeaving(true), onFinish: () => setLeaving(false) },
                            )
                        }
                    >
                        Try a payment
                    </Button>
                )}
                <Button variant={account.is_test && account.tried_at ? 'default' : 'outline'} asChild>
                    <Link href="/settings/payments/online">
                        {account.is_test ? 'Enter live keys' : 'Change the keys'}
                    </Link>
                </Button>
                <ConfirmButton
                    label="Stop"
                    title={`Stop online payments with ${name}?`}
                    description="Guests can't pay online any more. What they paid already stays. To start again, you enter the keys again."
                    href="/settings/payments/online"
                    method="delete"
                />
            </div>
        </>
    );
}

function Way({ way }: { way: PaymentWay }) {
    const retirement = `/settings/payments/ways/${way.id}/retirement`;

    return (
        <li className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3">
            <div className="min-w-0 text-sm">
                <p className="flex flex-wrap items-center gap-2 font-medium break-words">
                    {way.name}
                    {way.retired_at && <Badge variant="secondary">Hidden</Badge>}
                </p>
                <p className="break-words text-muted-foreground tabular-nums">
                    {[way.account_name, way.account_number, way.code && 'QR code'].filter(Boolean).join(', ')}
                </p>
            </div>
            <div className="flex gap-2">
                <Button variant="outline" asChild>
                    <Link href={`/settings/payments/ways/${way.id}`} aria-label={`Change ${way.name}`}>
                        Change
                    </Link>
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    aria-label={way.retired_at ? `Show ${way.name} to guests` : `Hide ${way.name} from guests`}
                    onClick={() =>
                        way.retired_at
                            ? router.delete(retirement, { preserveScroll: true })
                            : router.post(retirement, {}, { preserveScroll: true })
                    }
                >
                    {way.retired_at ? 'Show' : 'Hide'}
                </Button>
            </div>
        </li>
    );
}

/** Open at once for the first one, because the page is about nothing else then. */
function AddWay({ isFirst }: { isFirst: boolean }) {
    const [isOpen, setOpen] = useState(isFirst);
    const form = useForm(newWay);

    if (!isOpen) {
        return (
            <Button type="button" variant="outline" className="w-fit" onClick={() => setOpen(true)}>
                Add another
            </Button>
        );
    }

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/settings/payments/ways', {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => {
                        form.reset();
                        setOpen(false);
                    },
                });
            }}
        >
            <PaymentWayFields form={form} />
            <div className="flex gap-2">
                <Button type="submit" disabled={form.processing}>
                    Add
                </Button>
                {!isFirst && (
                    <Button type="button" variant="outline" onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                )}
            </div>
        </form>
    );
}

function RefundLimit({ limit }: { limit: number | null }) {
    const form = useForm({ refund_limit_centavos: limit });
    const { data, setData, errors } = form;
    const [isLimited, setIsLimited] = useState(limit !== null);

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/payments/refund-limit', { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <div role="radiogroup" aria-label="Who gives money back">
                <RadioChoice
                    name="refunds"
                    title="Every Manager"
                    checked={!isLimited}
                    onSelect={() => {
                        setIsLimited(false);
                        setData('refund_limit_centavos', null);
                    }}
                />
                <RadioChoice
                    name="refunds"
                    title="An Admin, for large amounts"
                    checked={isLimited}
                    onSelect={() => setIsLimited(true)}
                >
                    Managers can still give back smaller ones.
                </RadioChoice>
            </div>
            {isLimited && (
                <Field
                    id="refund_limit_centavos"
                    label="Managers can give back up to"
                    hint="For each booking, all refunds together."
                    error={errors.refund_limit_centavos}
                >
                    <MoneyInput
                        id="refund_limit_centavos"
                        required
                        className="max-w-48"
                        aria-invalid={errors.refund_limit_centavos ? true : undefined}
                        centavos={data.refund_limit_centavos}
                        onCentavosChange={(amount) => setData('refund_limit_centavos', amount)}
                    />
                </Field>
            )}
            <Button type="submit" variant="outline" className="w-fit" disabled={form.processing}>
                Save
            </Button>
        </form>
    );
}

function BalanceDue({ days }: { days: number }) {
    const form = useForm({ balance_due_days: days });
    const { data, setData, errors } = form;
    const isEarlier = data.balance_due_days !== 0;

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/payments', { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <p className="max-w-prose text-sm text-muted-foreground">
                Guests pay the downpayment first. Each package says how much that is.
            </p>
            <div role="radiogroup" aria-label="When the rest is due">
                <RadioChoice
                    name="balance"
                    title="When they check in"
                    checked={!isEarlier}
                    onSelect={() => setData('balance_due_days', 0)}
                />
                <RadioChoice
                    name="balance"
                    title="Some days before the trip"
                    checked={isEarlier}
                    onSelect={() => setData('balance_due_days', days || 7)}
                >
                    We remind them 3 days before it is due.
                </RadioChoice>
            </div>
            {isEarlier && (
                <Field id="balance_due_days" label="Days before the trip" error={errors.balance_due_days}>
                    <Input
                        id="balance_due_days"
                        type="number"
                        min={1}
                        max={365}
                        required
                        className="max-w-32"
                        aria-invalid={errors.balance_due_days ? true : undefined}
                        value={data.balance_due_days || ''}
                        onChange={(event) => setData('balance_due_days', event.target.valueAsNumber)}
                    />
                </Field>
            )}
            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" variant="outline" disabled={form.processing}>
                    Save
                </Button>
                <p className="text-sm text-muted-foreground">Bookings you already took keep their day.</p>
            </div>
        </form>
    );
}
