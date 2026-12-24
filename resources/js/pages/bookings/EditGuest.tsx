import { Link, useForm } from '@inertiajs/react';
import { useMemo } from 'react';
import { ExtraChoices } from '@/components/extra-choices';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { RateSelect } from '@/components/rate-select';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { countryName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Booking, Extra, Guest } from '@/types';

const textFields = [
    'first_name',
    'last_name',
    'birthday',
    'address',
    'nationality',
    'email',
    'contact_number',
    'whatsapp_number',
] as const;

type TextField = (typeof textFields)[number];

interface Props {
    booking: Pick<Booking, 'id' | 'reference' | 'rates'>;
    guest: Pick<Guest, 'id' | 'is_lead' | 'rate_name' | 'extras' | 'cancelled_at' | TextField>;
    countries: string[];
    /** Where the person's bookings live: Managers and agents have pages of their own. */
    base: string;
    can_change_price: boolean;
    /** What the guest has and can add. */
    extras: Extra[];
}

export default function EditGuest({ booking, guest, countries, base, can_change_price, extras }: Props) {
    const form = useForm({
        ...(Object.fromEntries(textFields.map((name) => [name, guest[name] ?? ''])) as Record<TextField, string>),
        rate_name: guest.rate_name,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const choices = useMemo(
        () =>
            countries
                .map((code) => ({ code, name: countryName(code) }))
                .sort(
                    // Most guests are Filipino, so the Philippines comes first...
                    (a, b) => Number(b.code === 'PH') - Number(a.code === 'PH') || a.name.localeCompare(b.name, 'en'),
                ),
        [countries],
    );
    const name = [guest.first_name, guest.last_name].filter(Boolean).join(' ');

    const text = (field: TextField) => ({
        id: field,
        value: data[field],
        'aria-invalid': errors[field] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(field, event.target.value),
    });

    return (
        <PortalLayout
            title={name || 'Guest without a name yet'}
            actions={
                <Button variant="outline" asChild>
                    <Link href={`${base}/${booking.id}`}>Back to {booking.reference}</Link>
                </Button>
            }
        >
            {guest.cancelled_at ? (
                <p>This guest is cancelled, so their details can't change.</p>
            ) : (
                <form
                    className="grid gap-10"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`${base}/${booking.id}/guests/${guest.id}`, {
                            preserveScroll: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Section title="Name">
                        <Pair>
                            <Field
                                id="last_name"
                                label="Last name"
                                hint="As on the passport or ID. A guest with only one name has it here."
                                error={errors.last_name}
                            >
                                <Input {...text('last_name')} required={guest.is_lead} maxLength={100} />
                            </Field>
                            <Field id="first_name" label="First name" error={errors.first_name}>
                                <Input {...text('first_name')} maxLength={100} />
                            </Field>
                        </Pair>
                    </Section>
                    <Section title="Details">
                        <Pair>
                            <Field id="birthday" label="Birthday" error={errors.birthday}>
                                <Input {...text('birthday')} type="date" min="1900-01-01" />
                            </Field>
                            <Field id="nationality" label="Nationality" error={errors.nationality}>
                                <Select value={data.nationality} onValueChange={(code) => setData('nationality', code)}>
                                    <SelectTrigger
                                        id="nationality"
                                        className="w-full"
                                        aria-invalid={errors.nationality ? true : undefined}
                                    >
                                        <SelectValue placeholder="Choose a country" />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {choices.map((country) => (
                                            <SelectItem key={country.code} value={country.code}>
                                                {country.name}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                            </Field>
                        </Pair>
                        <Field id="address" label="Address" error={errors.address}>
                            <Textarea {...text('address')} rows={3} maxLength={500} />
                        </Field>
                    </Section>
                    <Section title="Contact">
                        <Pair>
                            <Field
                                id="contact_number"
                                label="Contact number"
                                hint="With the country code, such as +63 917 555 0101."
                                error={errors.contact_number}
                            >
                                <Input {...text('contact_number')} type="tel" maxLength={40} />
                            </Field>
                            <Field id="whatsapp_number" label="WhatsApp number" error={errors.whatsapp_number}>
                                <Input {...text('whatsapp_number')} type="tel" maxLength={40} />
                            </Field>
                        </Pair>
                        <Field id="email" label="Email" error={errors.email}>
                            <Input {...text('email')} type="email" className="sm:max-w-sm" maxLength={255} />
                        </Field>
                    </Section>
                    {can_change_price && booking.rates.length > 0 && (
                        <Section title="Price">
                            <RateSelect
                                rates={booking.rates}
                                value={data.rate_name}
                                onChange={(rate) => setData('rate_name', rate)}
                                error={errors.rate_name}
                            />
                        </Section>
                    )}
                    <SaveBar
                        label="Save"
                        processing={form.processing}
                        error={errors.status ?? (form.hasErrors ? 'Check the marked fields.' : null)}
                    />
                </form>
            )}
            {can_change_price && !guest.cancelled_at && extras.length > 0 && (
                <ExtrasForm href={`${base}/${booking.id}/guests/${guest.id}/extras`} guest={guest} extras={extras} />
            )}
        </PortalLayout>
    );
}

function ExtrasForm({ href, guest, extras }: { href: string; guest: Pick<Guest, 'extras'>; extras: Extra[] }) {
    const form = useForm({ names: guest.extras.map((extra) => extra.name) });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="mt-10 border-t pt-10"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(href, { preserveScroll: true });
            }}
        >
            <Section title="Extras">
                <ExtraChoices
                    legend="What this guest added. Each keeps the price of the day it was added."
                    extras={extras}
                    chosen={form.data.names}
                    onChange={(names) => form.setData('names', names)}
                    error={errors.extras ?? errors.status}
                />
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save extras
                    </Button>
                </div>
            </Section>
        </form>
    );
}
