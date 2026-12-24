import { router } from '@inertiajs/react';
import { ChevronDown } from 'lucide-react';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { countryName } from '@/lib/format';

const lengths = { day: '1 day', few: '2 or 3 days', long: '4 days or more' };

export type Length = keyof typeof lengths;

export interface TripFilter {
    date: string | null;
    guests: number;
    /** Two letters. Only on the site of a company that goes to several countries. */
    country: string | null;
    place: string | null;
    kind: string | null;
    length: Length | null;
}

/** What the trips with seats on these dates have. */
export interface TripChoices {
    /** Each with its two letters. */
    countries: [name: string, code: string][];
    places: string[];
    kinds: string[];
    lengths: Length[];
}

const pill =
    'min-h-12 rounded-pill border px-5 text-base font-medium outline-none transition-colors focus-visible:ring-[3px] focus-visible:ring-ring';

/** The query of the front page, without what isn't chosen. */
export const toQuery = ({ date, guests, country, place, kind, length }: TripFilter) => ({
    ...(date && { date }),
    ...(guests > 1 && { guests }),
    ...(country && { country }),
    ...(place && { place }),
    ...(kind && { kind }),
    ...(length && { length }),
});

/** Narrow the list by country, place, length and kind. Only shows what makes a difference. */
export function TripFilters({ filters, choices }: { filters: TripFilter; choices: TripChoices }) {
    const change = (changes: Partial<TripFilter>) =>
        router.get('/', toQuery({ ...filters, ...changes }), { preserveScroll: true, preserveState: true });
    const { country, place, kind, length } = filters;
    const countries = choices.countries.map(([, code]) => code);
    const nameOf = (code: string) => choices.countries.find(([, other]) => other === code)?.[0] ?? countryName(code);
    const hasCountries = countries.length > 1 || country !== null;
    const kinds = withChosen(choices.kinds, kind);
    const hasPlaces = choices.places.length > 1 || place !== null;
    const hasLengths = choices.lengths.length > 1 || length !== null;

    if (!hasCountries && !hasPlaces && !hasLengths && kinds.length === 0) {
        return null;
    }

    return (
        <div role="group" aria-label="Narrow the trips" className="flex flex-wrap gap-2">
            {hasCountries && (
                <PillSelect
                    label="Country"
                    value={country ?? ''}
                    // A place of the last country is not in this one...
                    onChange={(value) => change({ country: value || null, place: null })}
                >
                    <option value="">Any country</option>
                    {withChosen(countries, country).map((code) => (
                        <option key={code} value={code}>
                            {nameOf(code)}
                        </option>
                    ))}
                </PillSelect>
            )}
            {hasPlaces && (
                <PillSelect label="Place" value={place ?? ''} onChange={(value) => change({ place: value || null })}>
                    <option value="">Any place</option>
                    {withChosen(choices.places, place).map((name) => (
                        <option key={name}>{name}</option>
                    ))}
                </PillSelect>
            )}
            {hasLengths && (
                <PillSelect
                    label="Length"
                    value={length ?? ''}
                    onChange={(value) => change({ length: (value || null) as Length | null })}
                >
                    <option value="">Any length</option>
                    {withChosen(choices.lengths, length).map((name) => (
                        <option key={name} value={name}>
                            {lengths[name]}
                        </option>
                    ))}
                </PillSelect>
            )}
            {kinds.map((name) => (
                <button
                    key={name}
                    type="button"
                    aria-pressed={name === kind}
                    className={cn(
                        pill,
                        name === kind
                            ? 'border-primary bg-primary text-primary-foreground'
                            : 'hover:border-primary hover:bg-(--brand-tint)',
                    )}
                    onClick={() => change({ kind: name === kind ? null : name })}
                >
                    {name}
                </button>
            ))}
        </div>
    );
}

/** What someone chose stays in the list when another date has none of it. */
const withChosen = <T extends string>(names: T[], chosen: T | null): T[] =>
    chosen !== null && !names.includes(chosen) ? [...names, chosen] : names;

interface PillSelectProps {
    label: string;
    value: string;
    onChange: (value: string) => void;
    children: ReactNode;
}

function PillSelect({ label, value, onChange, children }: PillSelectProps) {
    return (
        <span className="relative">
            <select
                aria-label={label}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className={cn(
                    pill,
                    'appearance-none bg-white pr-11 hover:border-primary',
                    value !== '' && 'border-primary bg-(--brand-tint)',
                )}
            >
                {children}
            </select>
            <ChevronDown
                aria-hidden="true"
                className="pointer-events-none absolute top-1/2 right-4 size-5 -translate-y-1/2"
            />
        </span>
    );
}
