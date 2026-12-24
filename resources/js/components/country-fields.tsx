import { Field } from '@/components/field';
import { inOrder, zoneName } from '@/lib/format';

export const selectBox =
    'h-11 w-full rounded-md border border-input bg-card px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive sm:max-w-80 md:h-10 md:text-[0.9375rem]';

const clockNow = (zone: string) =>
    new Intl.DateTimeFormat('en-PH', { timeStyle: 'short', timeZone: zone }).format(new Date());

interface Props {
    /** Empty when the company runs all of its trips in one country. */
    countries: string[];
    /** The clocks of each country. */
    timeZones: Record<string, string[]>;
    data: { country: string; time_zone: string };
    onChange: (changes: { country?: string; time_zone: string }) => void;
    errors: Record<string, string | undefined>;
    /** What the clock is for. */
    label: string;
}

/** The country, and whose clock it follows there. Most companies never see either question. */
export function CountryFields({ countries, timeZones, data, onChange, errors, label }: Props) {
    const zones = timeZones[data.country] ?? [];

    return (
        <>
            {countries.length > 0 && (
                <Field id="country" label="Country" error={errors.country}>
                    <select
                        id="country"
                        required
                        aria-invalid={errors.country ? true : undefined}
                        value={data.country}
                        onChange={(event) => onChange({ country: event.target.value, time_zone: '' })}
                        className={selectBox}
                    >
                        {inOrder(countries).map(({ code, name }) => (
                            <option key={code} value={code}>
                                {name}
                            </option>
                        ))}
                    </select>
                </Field>
            )}
            {zones.length > 1 && (
                <Field
                    id="time_zone"
                    label={label}
                    hint="This country has several clocks. Guests read the times on this one."
                    error={errors.time_zone}
                >
                    <select
                        id="time_zone"
                        required
                        aria-invalid={errors.time_zone ? true : undefined}
                        value={data.time_zone}
                        onChange={(event) => onChange({ time_zone: event.target.value })}
                        className={selectBox}
                    >
                        <option value="">Choose a city with the same time</option>
                        {zones.map((zone) => (
                            <option key={zone} value={zone}>
                                {zoneName(zone)}, now {clockNow(zone)}
                            </option>
                        ))}
                    </select>
                </Field>
            )}
        </>
    );
}
