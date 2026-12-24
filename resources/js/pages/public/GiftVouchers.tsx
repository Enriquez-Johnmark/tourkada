import { useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Field, FieldError } from '@/components/field';
import { MoneyInput } from '@/components/money-input';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { VoucherCard, VoucherCodeInput } from '@/components/voucher-card';
import { formatPrice } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { SharedProps } from '@/types';

/** The amounts that most people give, in centavos. */
const AMOUNTS = [100_000, 250_000, 500_000, 1_000_000];

/** Where someone buys a gift voucher, or sees what is left on one. */
export default function GiftVouchers({ is_on_sale }: { is_on_sale: boolean }) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SitePage
            title={is_on_sale ? 'Give a trip' : 'Gift vouchers'}
            intro={
                is_on_sale
                    ? `With a voucher from ${site.name}, they choose the trip and the day themselves. It never expires.`
                    : 'We don’t sell new vouchers now. Yours still works, and it never expires.'
            }
        >
            {is_on_sale && <Order company={site.name} />}
            <Balance />
        </SitePage>
    );
}

function Order({ company }: { company: string }) {
    const [isOwn, setIsOwn] = useState(false);
    const form = useForm<{
        amount_centavos: number | null;
        for_name: string;
        message: string;
        buyer_name: string;
        buyer_email: string;
        website: string;
    }>({ amount_centavos: AMOUNTS[1], for_name: '', message: '', buyer_name: '', buyer_email: '', website: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="mx-auto grid max-w-7xl gap-12 px-5 pt-10 sm:px-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,28rem)] lg:gap-16"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/gift-vouchers', { onError: focusFirstError });
            }}
        >
            <div className="grid max-w-2xl content-start gap-6">
                <fieldset className="grid gap-3">
                    <legend className="mb-3 text-2xl font-bold tracking-tight">How much do you want to give?</legend>
                    <div className="flex flex-wrap gap-2">
                        {AMOUNTS.map((amount) => (
                            <AmountPill
                                key={amount}
                                label={formatPrice(amount)}
                                isChosen={!isOwn && data.amount_centavos === amount}
                                onChoose={() => {
                                    setIsOwn(false);
                                    setData('amount_centavos', amount);
                                }}
                            />
                        ))}
                        <AmountPill
                            label="Another amount"
                            isChosen={isOwn}
                            onChoose={() => {
                                setIsOwn(true);
                                setData('amount_centavos', null);
                            }}
                        />
                    </div>
                    {!isOwn && <FieldError message={errors.amount_centavos} />}
                </fieldset>
                {isOwn && (
                    <Field
                        id="amount_centavos"
                        label="Amount"
                        hint="From ₱500 to ₱100,000."
                        error={errors.amount_centavos}
                    >
                        <MoneyInput
                            id="amount_centavos"
                            required
                            className="h-12 max-w-xs text-base"
                            aria-invalid={errors.amount_centavos ? true : undefined}
                            centavos={data.amount_centavos}
                            onCentavosChange={(amount) => setData('amount_centavos', amount)}
                        />
                    </Field>
                )}
                <h2 className="pt-4 text-2xl font-bold tracking-tight">Who is it for?</h2>
                <Field id="for_name" label="Their name (optional)" error={errors.for_name}>
                    <Input
                        id="for_name"
                        className="h-12 text-base"
                        maxLength={80}
                        autoComplete="off"
                        aria-invalid={errors.for_name ? true : undefined}
                        value={data.for_name}
                        onChange={(event) => setData('for_name', event.target.value)}
                    />
                </Field>
                <Field id="message" label="A few words from you (optional)" error={errors.message}>
                    <Textarea
                        id="message"
                        className="text-base"
                        rows={3}
                        maxLength={300}
                        aria-invalid={errors.message ? true : undefined}
                        value={data.message}
                        onChange={(event) => setData('message', event.target.value)}
                    />
                </Field>
                <h2 className="pt-4 text-2xl font-bold tracking-tight">Who are you?</h2>
                <div className="grid gap-6 sm:grid-cols-2">
                    <Field id="buyer_name" label="Your name" error={errors.buyer_name}>
                        <Input
                            id="buyer_name"
                            className="h-12 text-base"
                            required
                            maxLength={150}
                            autoComplete="name"
                            aria-invalid={errors.buyer_name ? true : undefined}
                            value={data.buyer_name}
                            onChange={(event) => setData('buyer_name', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="buyer_email"
                        label="Your email address"
                        hint="We send the voucher here, so you can give it yourself."
                        error={errors.buyer_email}
                    >
                        <Input
                            id="buyer_email"
                            type="email"
                            className="h-12 text-base"
                            required
                            maxLength={255}
                            autoComplete="email"
                            aria-invalid={errors.buyer_email ? true : undefined}
                            value={data.buyer_email}
                            onChange={(event) => setData('buyer_email', event.target.value)}
                        />
                    </Field>
                </div>
                <div hidden>
                    <label htmlFor="website">Leave this empty</label>
                    <input
                        id="website"
                        tabIndex={-1}
                        autoComplete="off"
                        value={data.website}
                        onChange={(event) => setData('website', event.target.value)}
                    />
                </div>
                <FieldError message={errors.status} />
                <Button type="submit" className="h-14 w-fit px-7 text-base font-semibold" disabled={form.processing}>
                    {form.processing ? 'One moment…' : 'Go on to pay'}
                </Button>
            </div>
            {/* On a phone it would only push the form away... */}
            <aside aria-label="How it will look" className="hidden content-start gap-4 lg:grid">
                <VoucherCard
                    company={company}
                    amount={data.amount_centavos}
                    forName={data.for_name.trim() || null}
                    message={data.message.trim() || null}
                    from={data.buyer_name.trim() || null}
                    seed={company}
                />
                <ul className="grid gap-2 text-base text-muted-foreground">
                    <li>The voucher and its code come by email once we have your payment.</li>
                    <li>It pays for any trip on this site, and for more than one if some of it is left.</li>
                </ul>
            </aside>
        </form>
    );
}

function AmountPill({ label, isChosen, onChoose }: { label: string; isChosen: boolean; onChoose: () => void }) {
    return (
        <label className="flex min-h-12 cursor-pointer items-center rounded-pill border border-input px-5 text-base font-semibold tabular-nums has-checked:border-primary has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring">
            <input type="radio" name="amount" className="sr-only" checked={isChosen} onChange={onChoose} />
            {label}
        </label>
    );
}

function Balance() {
    const form = useForm({ code: '' });
    const { errors } = form;

    return (
        <div className="mx-auto max-w-7xl px-5 pt-16 sm:px-8">
            <form
                className="grid gap-4 rounded-3xl bg-(--brand-panel) p-6 sm:p-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/gift-vouchers/balance', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <h2 className="text-2xl font-bold tracking-tight">Do you have a voucher?</h2>
                <p className="max-w-prose text-base">
                    Book any trip, and type the code on the page where you pay. Here you can see what is left on it.
                </p>
                <Field id="code" label="Code on the voucher" error={errors.code}>
                    <VoucherCodeInput
                        id="code"
                        required
                        className="bg-white"
                        aria-invalid={errors.code ? true : undefined}
                        value={form.data.code}
                        onChange={(event) => form.setData('code', event.target.value)}
                    />
                </Field>
                <Button
                    type="submit"
                    variant="outline"
                    className="h-12 w-fit px-5 text-base"
                    disabled={form.processing}
                >
                    {form.processing ? 'Looking…' : 'See what is left'}
                </Button>
            </form>
        </div>
    );
}
