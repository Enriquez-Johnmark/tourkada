import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';

/** For someone at the counter or in a chat, who paid already. */
export default function Create({ ways, today }: { ways: string[]; today: string }) {
    const form = useForm<{
        amount_centavos: number | null;
        way: string;
        paid_on: string;
        payment_number: string;
        for_name: string;
        message: string;
        buyer_name: string;
        buyer_email: string;
    }>({
        amount_centavos: null,
        way: ways[0],
        paid_on: today,
        payment_number: '',
        for_name: '',
        message: '',
        buyer_name: '',
        buyer_email: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <PortalLayout isForm title="Sell a gift voucher" back={{ href: '/vouchers', label: 'gift vouchers' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/vouchers', { onError: focusFirstError });
                }}
            >
                <Section title="Payment" hint="The voucher works at once, so save it when you have the money.">
                    <Pair>
                        <Field
                            id="amount_centavos"
                            label="Amount"
                            hint="From ₱500 to ₱100,000. It can't be changed later."
                            error={errors.amount_centavos}
                        >
                            <MoneyInput
                                id="amount_centavos"
                                required
                                aria-invalid={errors.amount_centavos ? true : undefined}
                                centavos={data.amount_centavos}
                                onCentavosChange={(amount) => setData('amount_centavos', amount)}
                            />
                        </Field>
                        <Field id="way" label="Paid by" error={errors.way}>
                            <Select value={data.way} onValueChange={(way) => setData('way', way)}>
                                <SelectTrigger id="way" className="w-full" aria-invalid={errors.way ? true : undefined}>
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
                        <Field id="payment_number" label="Receipt number (optional)" error={errors.payment_number}>
                            <Input
                                id="payment_number"
                                maxLength={60}
                                autoComplete="off"
                                aria-invalid={errors.payment_number ? true : undefined}
                                value={data.payment_number}
                                onChange={(event) => setData('payment_number', event.target.value)}
                            />
                        </Field>
                    </Pair>
                </Section>
                <Section title="Buyer">
                    <Pair>
                        <Field id="buyer_name" label="Name (optional)" error={errors.buyer_name}>
                            <Input
                                id="buyer_name"
                                maxLength={150}
                                autoComplete="off"
                                aria-invalid={errors.buyer_name ? true : undefined}
                                value={data.buyer_name}
                                onChange={(event) => setData('buyer_name', event.target.value)}
                            />
                        </Field>
                        <Field
                            id="buyer_email"
                            label="Email address (optional)"
                            hint="We send the voucher here. Without it, print the voucher on the next page."
                            error={errors.buyer_email}
                        >
                            <Input
                                id="buyer_email"
                                type="email"
                                maxLength={255}
                                autoComplete="off"
                                aria-invalid={errors.buyer_email ? true : undefined}
                                value={data.buyer_email}
                                onChange={(event) => setData('buyer_email', event.target.value)}
                            />
                        </Field>
                    </Pair>
                </Section>
                <Section title="On the voucher">
                    <Field id="for_name" label="Who it is for (optional)" error={errors.for_name}>
                        <Input
                            id="for_name"
                            maxLength={80}
                            autoComplete="off"
                            aria-invalid={errors.for_name ? true : undefined}
                            value={data.for_name}
                            onChange={(event) => setData('for_name', event.target.value)}
                        />
                    </Field>
                    <Field id="message" label="A few words from the buyer (optional)" error={errors.message}>
                        <Textarea
                            id="message"
                            rows={3}
                            maxLength={300}
                            aria-invalid={errors.message ? true : undefined}
                            value={data.message}
                            onChange={(event) => setData('message', event.target.value)}
                        />
                    </Field>
                </Section>
                <SaveBar
                    label="Sell this voucher"
                    processing={form.processing}
                    error={errors.status}
                    isDirty={form.isDirty}
                />
            </form>
        </PortalLayout>
    );
}
