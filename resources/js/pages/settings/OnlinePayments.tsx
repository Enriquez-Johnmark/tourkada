import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { RadioChoice } from '@/components/radio-choice';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { providerNames } from '@/lib/providers';
import type { PaymentProvider } from '@/types';

/** Where the keys are, in the words of each provider. */
const places: Record<PaymentProvider, string> = {
    paymongo: 'In PayMongo, open Developers, then API keys.',
    maya: 'In Maya Business Manager, open API keys. Maya gives you test keys on its developer site.',
    xendit: 'In Xendit, open Settings, then API keys. The key needs permission to take and read payments.',
    practice: 'It only pretends, so you can see how guests pay. No money moves, and it needs no keys.',
};

interface Props {
    methods: { id: string; name: string }[];
    has_practice: boolean;
}

export default function OnlinePayments({ methods, has_practice }: Props) {
    const form = useForm<{
        provider: PaymentProvider;
        is_test: boolean;
        secret_key: string;
        public_key: string;
        methods: string[];
    }>({ provider: 'paymongo', is_test: true, secret_key: '', public_key: '', methods: ['card', 'gcash'] });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const providers: PaymentProvider[] = ['paymongo', 'maya', 'xendit', ...(has_practice ? ['practice' as const] : [])];
    const name = providerNames[data.provider];
    const hasKeys = data.provider !== 'practice';

    return (
        <PortalLayout
            title="Online payments"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings/payments">Back to how guests pay</Link>
                </Button>
            }
        >
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/settings/payments/online', { onError: focusFirstError });
                }}
            >
                <Section title="Your provider">
                    <div role="radiogroup" aria-label="Your provider" className="grid gap-x-6 sm:grid-cols-2">
                        {providers.map((provider) => (
                            <RadioChoice
                                key={provider}
                                name="provider"
                                title={providerNames[provider]}
                                checked={data.provider === provider}
                                onSelect={() => setData('provider', provider)}
                            />
                        ))}
                    </div>
                    <p className="max-w-prose text-sm text-muted-foreground">{places[data.provider]}</p>
                </Section>
                {hasKeys && (
                    <Section title="Your keys">
                        <div role="radiogroup" aria-label="Kind of keys">
                            <RadioChoice
                                name="kind"
                                title="Test keys"
                                checked={data.is_test}
                                onSelect={() => setData('is_test', true)}
                            >
                                Try it first, with no real money. Guests don't see it.
                            </RadioChoice>
                            <RadioChoice
                                name="kind"
                                title="Live keys"
                                checked={!data.is_test}
                                onSelect={() => setData('is_test', false)}
                            >
                                Guests can pay as soon as you save.
                            </RadioChoice>
                        </div>
                        {data.provider === 'maya' && (
                            <Field id="public_key" label="Public key" error={errors.public_key}>
                                <Input
                                    id="public_key"
                                    required
                                    maxLength={200}
                                    autoComplete="off"
                                    spellCheck={false}
                                    aria-invalid={errors.public_key ? true : undefined}
                                    value={data.public_key}
                                    onChange={(event) => setData('public_key', event.target.value)}
                                />
                            </Field>
                        )}
                        <Field
                            id="secret_key"
                            label="Secret key"
                            hint="We store it encrypted, and never show it again."
                            error={errors.secret_key}
                        >
                            <Input
                                id="secret_key"
                                type="password"
                                required
                                maxLength={200}
                                autoComplete="off"
                                aria-invalid={errors.secret_key ? true : undefined}
                                value={data.secret_key}
                                onChange={(event) => setData('secret_key', event.target.value)}
                            />
                        </Field>
                    </Section>
                )}
                {data.provider === 'paymongo' && (
                    <Section title="Guests pay with">
                        <fieldset className="grid gap-1">
                            <legend className="mb-1 max-w-prose text-sm text-muted-foreground">
                                Choose only what is switched on in your PayMongo account.
                            </legend>
                            {methods.map((method) => (
                                <Label key={method.id} className="flex min-h-11 items-center gap-3 font-normal">
                                    <Checkbox
                                        checked={data.methods.includes(method.id)}
                                        onCheckedChange={(checked) =>
                                            setData(
                                                'methods',
                                                checked === true
                                                    ? [...data.methods, method.id]
                                                    : data.methods.filter((id) => id !== method.id),
                                            )
                                        }
                                    />
                                    {method.name}
                                </Label>
                            ))}
                        </fieldset>
                        <FieldError message={errors.methods} />
                    </Section>
                )}
                <div className="grid gap-3">
                    <FieldError message={errors.status} />
                    <div className="flex flex-wrap items-center gap-3">
                        <Button type="submit" disabled={form.processing}>
                            {form.processing ? `Asking ${name}…` : 'Save'}
                        </Button>
                        {hasKeys && (
                            <p className="text-sm text-muted-foreground">We check the keys with {name} first.</p>
                        )}
                    </div>
                </div>
            </form>
        </PortalLayout>
    );
}
