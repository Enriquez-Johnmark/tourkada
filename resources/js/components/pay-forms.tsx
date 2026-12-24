import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatPesos } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { pictureTypes } from '@/lib/pictures';
import type { PaymentWay } from '@/types';

export interface Online {
    /** The signed address that opens the provider's page. */
    action: string;
    provider: string;
    methods: string[];
    least_centavos: number;
}

/** Opens the page of the company's payment provider. */
export function PayOnline({ online, amount, left }: { online: Online; amount: number; left: number }) {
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

interface SendMoneyProps {
    action: string;
    reference: string;
    ways: PaymentWay[];
    today: string;
    amount: number;
    /** Everything that is still to pay. Empty when only this amount will do. */
    left?: number;
}

/** Where to send the money, and a form to show the receipt. */
export function SendMoney({ action, reference, ways, today, amount, left }: SendMoneyProps) {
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
                    {left !== undefined && (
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
                    )}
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
