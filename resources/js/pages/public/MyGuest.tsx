import { useForm } from '@inertiajs/react';
import { ExtraChoices, priceOfExtras } from '@/components/extra-choices';
import { Field, FieldError } from '@/components/field';
import { emptyGuest, GuestFields, type GuestFieldsData } from '@/components/guest-fields';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { formatPesos, rateName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Extra, Rate } from '@/types';

interface Props {
    reference: string;
    rates: Rate[];
    /** What someone who is added can add. */
    extras: Extra[];
    /** Nobody when someone is added. */
    guest: ({ id: number; is_lead: boolean } & { [K in keyof typeof emptyGuest]: string | null }) | null;
    countries: string[];
}

export default function MyGuest({ reference, rates, extras, guest, countries }: Props) {
    const form = useForm({
        guest: {
            ...(Object.fromEntries(
                Object.keys(emptyGuest).map((name) => [name, guest?.[name] ?? '']),
            ) as GuestFieldsData),
            rate_name: rates[0]?.name ?? null,
            extras: [],
        } as unknown as GuestFieldsData & { rate_name: string | null } & { extras: string[] },
    });
    const errors = form.errors as Record<string, string | undefined>;
    const added = priceOfExtras(extras, form.data.guest.extras);
    const change = (changes: Partial<GuestFieldsData & { rate_name: string | null }> | { extras: string[] }) =>
        form.setData('guest', { ...form.data.guest, ...changes } as typeof form.data.guest);
    const isLead = guest?.is_lead ?? false;

    return (
        <SitePage
            title={guest ? 'Guest details' : 'Add a guest'}
            intro={guest ? undefined : 'We hold the seat and write to you when it is confirmed.'}
            back={{ href: '/my-booking', label: `Back to booking ${reference}` }}
        >
            <form
                className="mx-auto grid max-w-7xl gap-6 px-5 pt-12 sm:px-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.submit(
                        guest ? 'put' : 'post',
                        guest ? `/my-booking/guests/${guest.id}` : '/my-booking/guests',
                        {
                            preserveScroll: 'errors',
                            onError: focusFirstError,
                        },
                    );
                }}
            >
                <div className="grid max-w-3xl gap-6">
                    {!guest && rates.length > 1 && (
                        <Field id="guest.rate_name" label="Price" error={errors['guest.rate_name'] ?? errors.rate_name}>
                            <select
                                id="guest.rate_name"
                                value={form.data.guest.rate_name ?? ''}
                                onChange={(event) => change({ rate_name: event.target.value || null })}
                                className="h-11 w-full rounded-xl border border-input bg-transparent px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
                            >
                                {rates.map((rate) => (
                                    <option key={rate.name ?? ''} value={rate.name ?? ''}>
                                        {rateName(rate.name)}: {formatPesos(rate.price_centavos)}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    )}
                    {!guest && rates.length === 1 && (
                        <p className="text-lg">
                            This adds {formatPesos(rates[0].price_centavos + added)} to your total.
                        </p>
                    )}
                    <GuestFields
                        prefix="guest."
                        data={form.data.guest}
                        onChange={change}
                        errors={errors}
                        countries={countries}
                        isLead={isLead}
                    />
                    <ExtraChoices
                        legend="Add for this guest (optional)"
                        extras={extras}
                        chosen={form.data.guest.extras}
                        onChange={(chosen) => change({ extras: chosen })}
                        error={errors.extras}
                    />
                    <div className="grid gap-3">
                        <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                            {guest ? 'Save changes' : 'Add guest'}
                        </Button>
                        <FieldError
                            message={
                                errors.status ??
                                errors.guest ??
                                errors.seats ??
                                (form.hasErrors ? 'Not saved. Check the marked fields.' : undefined)
                            }
                        />
                    </div>
                </div>
            </form>
        </SitePage>
    );
}
