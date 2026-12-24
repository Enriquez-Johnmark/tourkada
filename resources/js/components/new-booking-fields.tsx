import { CountInput } from '@/components/count-input';
import { Field } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { formatPesos, plural, rateName } from '@/lib/format';
import type { Rate } from '@/types';

interface SeatCount {
    rate_name: string | null;
    count: number;
}

interface Lead {
    first_name: string;
    last_name: string;
    email: string;
    contact_number: string;
}

export interface NewGuests extends Lead {
    seats: SeatCount[];
}

/** One guest at the standard price, with nothing filled in. */
export function emptyGuests(rates: Rate[]): NewGuests {
    return {
        seats: rates.map((rate, index) => ({ rate_name: rate.name, count: index === 0 ? 1 : 0 })),
        first_name: '',
        last_name: '',
        email: '',
        contact_number: '',
    };
}

interface GuestCountsProps {
    rates: Rate[];
    seats: SeatCount[];
    onChange: (seats: SeatCount[]) => void;
    isInvalid: boolean;
}

/** How many guests pay each price, and what that comes to. */
export function GuestCounts({ rates, seats, onChange, isInvalid }: GuestCountsProps) {
    const guests = seats.reduce((sum, choice) => sum + choice.count, 0);
    const total = seats.reduce((sum, choice, index) => sum + choice.count * rates[index].price_centavos, 0);

    return (
        <>
            <ul className="grid gap-3">
                {rates.map((rate, index) => (
                    <li key={rate.name} className="flex flex-wrap items-center justify-between gap-3">
                        <Label htmlFor={`count-${index}`} className="grid gap-0.5">
                            {rateName(rate.name)}
                            <span className="font-normal text-muted-foreground tabular-nums">
                                {formatPesos(rate.price_centavos)} each
                            </span>
                        </Label>
                        <CountInput
                            id={`count-${index}`}
                            name={rateName(rate.name)}
                            value={seats[index].count}
                            invalid={isInvalid}
                            onChange={(count) =>
                                onChange(
                                    seats.map((choice, position) =>
                                        position === index ? { ...choice, count } : choice,
                                    ),
                                )
                            }
                        />
                    </li>
                ))}
            </ul>
            <p aria-live="polite" className="text-sm tabular-nums">
                {plural(guests, 'guest')}, {formatPesos(total)} in all
            </p>
        </>
    );
}

interface BoatGuestsProps {
    /** For the boat, for a guest in its price, and for each one after them. */
    rates: Rate[];
    included: number;
    count: number;
    onChange: (count: number) => void;
    isInvalid: boolean;
}

/** How many come on a boat that one group has to itself, and what that comes to. */
export function BoatGuests({ rates, included, count, onChange, isInvalid }: BoatGuestsProps) {
    const [boat, , extra] = rates;
    const total = boat.price_centavos + Math.max(count - included, 0) * extra.price_centavos;

    return (
        <>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Label htmlFor="count" className="grid gap-0.5">
                    Guests
                    <span className="font-normal text-muted-foreground tabular-nums">
                        {formatPesos(boat.price_centavos)} for up to {plural(included, 'guest')}, then{' '}
                        {formatPesos(extra.price_centavos)} each
                    </span>
                </Label>
                <CountInput id="count" name="guests" value={count} invalid={isInvalid} onChange={onChange} />
            </div>
            <p aria-live="polite" className="text-sm tabular-nums">
                {plural(count, 'guest')}, {formatPesos(total)} in all
            </p>
        </>
    );
}

interface LeadGuestProps {
    data: Lead;
    onChange: (changes: Partial<Lead>) => void;
    errors: Record<string, string | undefined>;
}

export function LeadGuest({ data, onChange, errors }: LeadGuestProps) {
    const text = (name: keyof Lead) => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => onChange({ [name]: event.target.value }),
    });

    return (
        <Section title="Lead guest">
            <Pair>
                <Field
                    id="last_name"
                    label="Last name"
                    hint="A guest with only one name has it here."
                    error={errors.last_name}
                >
                    <Input {...text('last_name')} required maxLength={100} />
                </Field>
                <Field id="first_name" label="First name (optional)" error={errors.first_name}>
                    <Input {...text('first_name')} maxLength={100} />
                </Field>
            </Pair>
            <Pair>
                <Field
                    id="contact_number"
                    label="Contact number"
                    hint="With the country code. An email address works too."
                    error={errors.contact_number}
                >
                    <Input {...text('contact_number')} type="tel" maxLength={40} />
                </Field>
                <Field id="email" label="Email" error={errors.email}>
                    <Input {...text('email')} type="email" maxLength={255} />
                </Field>
            </Pair>
            <p className="text-sm text-muted-foreground">Add the other guests' names and details after you save.</p>
        </Section>
    );
}
