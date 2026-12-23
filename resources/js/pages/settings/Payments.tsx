import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { newWay, PaymentWayFields } from '@/components/payment-way-fields';
import { RadioChoice } from '@/components/radio-choice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { PaymentWay } from '@/types';

export default function Payments({ ways, balance_due_days }: { ways: PaymentWay[]; balance_due_days: number }) {
    return (
        <PortalLayout
            title="How guests pay"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                Guests send money straight to your account and show you the receipt. You check it, and their seats are
                confirmed.
            </p>
            <div className="grid gap-10">
                <Section title="Where guests send money">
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
            </div>
        </PortalLayout>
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
