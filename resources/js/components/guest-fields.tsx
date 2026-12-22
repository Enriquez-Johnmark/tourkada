import { useMemo } from 'react';
import { Field } from '@/components/field';
import { Pair } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { countryName } from '@/lib/format';

export interface GuestFieldsData {
    [key: string]: string | null;
    first_name: string;
    last_name: string;
    birthday: string;
    nationality: string;
    address: string;
    email: string;
    contact_number: string;
    whatsapp_number: string;
}

export const emptyGuest: GuestFieldsData = {
    first_name: '',
    last_name: '',
    birthday: '',
    nationality: '',
    address: '',
    email: '',
    contact_number: '',
    whatsapp_number: '',
};

interface Props {
    /** The start of the fields' names in the form, such as "guests.0.". */
    prefix: string;
    data: GuestFieldsData;
    onChange: (changes: Partial<GuestFieldsData>) => void;
    errors: Record<string, string | undefined>;
    countries: string[];
    isLead: boolean;
    /** The page with the terms and prices already asked for an email address elsewhere, or can't change it here. */
    withoutEmail?: boolean;
}

/** Everything a company asks about a guest. The phone's own country list opens faster than one of ours. */
export function GuestFields({ prefix, data, onChange, errors, countries, isLead, withoutEmail }: Props) {
    const choices = useMemo(
        () =>
            countries
                .map((code) => ({ code, name: countryName(code) }))
                .sort(
                    (a, b) => Number(b.code === 'PH') - Number(a.code === 'PH') || a.name.localeCompare(b.name, 'en'),
                ),
        [countries],
    );
    const bind = (name: keyof GuestFieldsData & string) => ({
        id: `${prefix}${name}`,
        className: 'h-11 text-base',
        value: data[name] ?? '',
        'aria-invalid': errors[`${prefix}${name}`] ? true : undefined,
        onChange: (event: { target: { value: string } }) => onChange({ [name]: event.target.value }),
    });
    const field = (name: string) => ({ id: `${prefix}${name}`, error: errors[`${prefix}${name}`] });
    // Browsers fill in the details of the person who books, never of the others...
    const auto = (token: string) => (isLead ? token : 'off');

    return (
        <div className="grid gap-5">
            <Pair>
                <Field
                    {...field('last_name')}
                    label="Last name"
                    hint="As on the passport or ID. If you have one name, write it here."
                >
                    <Input {...bind('last_name')} required maxLength={100} autoComplete={auto('family-name')} />
                </Field>
                <Field {...field('first_name')} label="First name (optional)">
                    <Input {...bind('first_name')} maxLength={100} autoComplete={auto('given-name')} />
                </Field>
            </Pair>
            <Pair>
                <Field {...field('birthday')} label="Birthday">
                    <Input {...bind('birthday')} type="date" min="1900-01-01" required autoComplete={auto('bday')} />
                </Field>
                <Field {...field('nationality')} label="Nationality">
                    <select
                        {...bind('nationality')}
                        required
                        className="h-11 w-full rounded-md border border-input bg-transparent px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive"
                    >
                        <option value="">Choose a country</option>
                        {choices.map((country) => (
                            <option key={country.code} value={country.code}>
                                {country.name}
                            </option>
                        ))}
                    </select>
                </Field>
            </Pair>
            <Pair>
                {!withoutEmail && (
                    <Field
                        {...field('email')}
                        label={isLead ? 'Email' : 'Email (optional)'}
                        hint={isLead ? 'We send your booking to this address.' : undefined}
                    >
                        <Input
                            {...bind('email')}
                            type="email"
                            required={isLead}
                            maxLength={255}
                            autoComplete={auto('email')}
                        />
                    </Field>
                )}
                <Field
                    {...field('contact_number')}
                    label={isLead ? 'Contact number' : 'Contact number (optional)'}
                    hint={isLead ? 'With the country code, such as +63 917 555 0101.' : undefined}
                >
                    <Input
                        {...bind('contact_number')}
                        type="tel"
                        required={isLead}
                        maxLength={40}
                        autoComplete={auto('tel')}
                    />
                </Field>
                <Field {...field('whatsapp_number')} label="WhatsApp number (optional)">
                    <Input {...bind('whatsapp_number')} type="tel" maxLength={40} autoComplete="off" />
                </Field>
            </Pair>
            <Field {...field('address')} label={isLead ? 'Address' : 'Address (optional)'}>
                <Textarea
                    {...bind('address')}
                    className="text-base"
                    rows={2}
                    required={isLead}
                    maxLength={500}
                    autoComplete={auto('street-address')}
                />
            </Field>
        </div>
    );
}
