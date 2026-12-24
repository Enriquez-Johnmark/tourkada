import { useForm } from '@inertiajs/react';
import { Link } from '@inertiajs/react';
import { CountryFields, selectBox } from '@/components/country-fields';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { RadioChoice } from '@/components/radio-choice';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { formatMinutes, HOME, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';

/** A ride as the office describes it. */
export interface OfficeRide {
    id: number;
    starts_from: string;
    goes_to: string | null;
    minutes: number;
    minutes_before: number;
    minutes_after: number;
    first_pickup: string;
    last_pickup: string;
    price_centavos: number;
    included: string[];
    waiting: string | null;
    description: string | null;
    vehicle_ids: number[];
    downpayment_percent: number;
    free_days: number;
    booking_cutoff_hours: number;
    is_offered: boolean;
    country: string;
    time_zone: string;
}

export interface Van {
    id: number;
    name: string;
    seats: number;
}

export interface RideOptions {
    vans: Van[];
    countries: string[];
    time_zones: Record<string, string[]>;
}

const costs = ['Fuel', 'Tolls', 'Parking'];
/** Every half hour up to 12 hours, then every hour of a day. */
const durations = Array.from({ length: 36 }, (_, index) => (index < 24 ? (index + 1) * 30 : (index - 11) * 60));
/** What most drivers want before the next guests. */
const REST = 60;

interface Props extends RideOptions {
    ride?: OfficeRide;
    /** The page of the ride, while guests can book it. */
    url?: string | null;
}

export function RideForm({ ride, url, vans, countries, time_zones }: Props) {
    const form = useForm({
        starts_from: ride?.starts_from ?? '',
        goes_to: ride?.goes_to ?? '',
        minutes: ride?.minutes.toString() ?? '',
        minutes_before: ride?.minutes_before.toString() ?? '30',
        minutes_after: ride?.minutes_after.toString() ?? '',
        first_pickup: ride?.first_pickup ?? '06:00',
        last_pickup: ride?.last_pickup ?? '20:00',
        price_centavos: ride?.price_centavos ?? null,
        included: ride?.included ?? ['Fuel', 'Tolls'],
        waiting: ride?.waiting ?? '',
        description: ride?.description ?? '',
        vehicle_ids: ride?.vehicle_ids ?? vans.map(({ id }) => id),
        downpayment_percent: ride?.downpayment_percent.toString() ?? '30',
        free_days: ride?.free_days.toString() ?? '1',
        booking_cutoff_hours: ride?.booking_cutoff_hours.toString() ?? '24',
        is_offered: ride?.is_offered ?? false,
        country: ride?.country ?? HOME,
        time_zone: ride?.time_zone ?? '',
        by_hours: ride !== undefined && ride.goes_to === null,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const text = (name: 'starts_from' | 'goes_to' | 'first_pickup' | 'last_pickup' | 'waiting' | 'description') => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });
    const number = (name: 'downpayment_percent' | 'free_days' | 'booking_cutoff_hours', max: number, min = 1) => ({
        id: name,
        type: 'number',
        inputMode: 'numeric' as const,
        min,
        max,
        required: true,
        className: 'sm:max-w-32',
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });
    /** After a long drive the van still has to come home, so the usual time follows from the ride. */
    const usualAfter = (minutes: string, byHours: boolean) =>
        minutes === '' ? '' : String(Math.min(byHours ? REST : Number(minutes) + REST, 1440));
    const changeRide = (minutes: string, byHours: boolean) => {
        const isUsual = data.minutes_after === usualAfter(data.minutes, data.by_hours);

        setData({
            ...data,
            minutes,
            by_hours: byHours,
            minutes_after: isUsual ? usualAfter(minutes, byHours) : data.minutes_after,
        });
    };
    const inAll = Number(data.minutes) + Number(data.minutes_before) + Number(data.minutes_after);
    const list = (name: 'included', item: string, isChosen: boolean) =>
        setData(name, isChosen ? [...data[name], item] : data[name].filter((other) => other !== item));

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                form.transform(({ by_hours, ...values }) => ({ ...values, goes_to: by_hours ? null : values.goes_to }));

                const options = { preserveScroll: true, onError: focusFirstError };

                if (ride) {
                    form.put(`/rides/${ride.id}`, options);
                } else {
                    form.post('/rides', options);
                }
            }}
        >
            <Section title="The ride">
                <fieldset>
                    <legend className="mb-1 text-sm font-medium">What do guests book?</legend>
                    <RadioChoice
                        name="by_hours"
                        checked={!data.by_hours}
                        onSelect={() => changeRide(data.minutes, false)}
                        title="A ride to a place"
                    >
                        Such as from the airport to El Nido.
                    </RadioChoice>
                    <RadioChoice
                        name="by_hours"
                        checked={data.by_hours}
                        onSelect={() => changeRide(data.minutes, true)}
                        title="A van and driver for some hours"
                    >
                        They go where they like, and the van stays with them.
                    </RadioChoice>
                </fieldset>
                <Pair>
                    <Field
                        id="starts_from"
                        label="From"
                        hint="An airport or a town. Guests give the exact address when they book."
                        error={errors.starts_from}
                    >
                        <Input {...text('starts_from')} required maxLength={70} />
                    </Field>
                    {!data.by_hours && (
                        <Field
                            id="goes_to"
                            label="To"
                            hint="For the way back, add another ride with the same two names."
                            error={errors.goes_to}
                        >
                            <Input {...text('goes_to')} required maxLength={70} />
                        </Field>
                    )}
                </Pair>
                <Duration
                    id="minutes"
                    label={data.by_hours ? 'How long they have the van' : 'How long the ride takes'}
                    value={data.minutes}
                    onChange={(minutes) => changeRide(minutes, data.by_hours)}
                    error={errors.minutes}
                />
                <CountryFields
                    countries={countries}
                    timeZones={time_zones}
                    data={data}
                    onChange={(changes) => setData({ ...data, ...changes })}
                    errors={errors}
                    label="Whose time the ride uses"
                />
                <Field
                    id="description"
                    label="Good to know (optional)"
                    hint="Such as cool air, space for bags, or a stop for lunch."
                    error={errors.description}
                >
                    <Textarea {...text('description')} rows={3} maxLength={1000} />
                </Field>
            </Section>
            <Section title="Price">
                <Field
                    id="price_centavos"
                    label="Price of the whole van, with the driver"
                    error={errors.price_centavos}
                >
                    <MoneyInput
                        id="price_centavos"
                        required
                        className="sm:max-w-64"
                        aria-invalid={errors.price_centavos ? true : undefined}
                        centavos={data.price_centavos}
                        onCentavosChange={(centavos) => setData('price_centavos', centavos)}
                    />
                </Field>
                <fieldset>
                    <legend className="mb-1 text-sm font-medium">What is in the price?</legend>
                    <ul className="flex flex-wrap gap-x-6">
                        {costs.map((cost) => (
                            <li key={cost}>
                                <Label className="min-h-11 gap-3 font-normal">
                                    <Checkbox
                                        checked={data.included.includes(cost)}
                                        onCheckedChange={(checked) => list('included', cost, checked === true)}
                                    />
                                    {cost}
                                </Label>
                            </li>
                        ))}
                    </ul>
                    <p className="text-xs text-muted-foreground">Guests read what isn't included too.</p>
                </fieldset>
                <Field
                    id="waiting"
                    label="Extra waiting (optional)"
                    hint="Such as: the first hour is free, then ₱300 for each hour."
                    error={errors.waiting}
                >
                    <Input {...text('waiting')} maxLength={200} />
                </Field>
            </Section>
            <Section title="Vans">
                {vans.length === 0 ? (
                    <p>
                        <Link href="/vehicles" className="underline underline-offset-4">
                            Add your vans
                        </Link>{' '}
                        first, with their seats for guests.
                    </p>
                ) : (
                    <fieldset>
                        <legend className="mb-1 text-sm font-medium">Which vans can do this ride?</legend>
                        <ul className="grid">
                            {vans.map(({ id, name, seats }) => (
                                <li key={id}>
                                    <Label className="min-h-11 gap-3 font-normal">
                                        <Checkbox
                                            checked={data.vehicle_ids.includes(id)}
                                            onCheckedChange={(checked) =>
                                                setData(
                                                    'vehicle_ids',
                                                    checked === true
                                                        ? [...data.vehicle_ids, id]
                                                        : data.vehicle_ids.filter((other) => other !== id),
                                                )
                                            }
                                        />
                                        <span className="font-medium">{name}</span>
                                        <span className="text-muted-foreground">{plural(seats, 'seat')}</span>
                                    </Label>
                                </li>
                            ))}
                        </ul>
                        <p className="text-xs text-muted-foreground">
                            Guests never choose the van. They get the smallest free one that fits.
                        </p>
                    </fieldset>
                )}
                <FieldError message={errors.vehicle_ids} />
            </Section>
            <Section title="Time">
                <Pair>
                    <Field id="first_pickup" label="First pick-up of a day" error={errors.first_pickup}>
                        <Input {...text('first_pickup')} type="time" required className="sm:max-w-40" />
                    </Field>
                    <Field id="last_pickup" label="Last pick-up of a day" error={errors.last_pickup}>
                        <Input {...text('last_pickup')} type="time" required className="sm:max-w-40" />
                    </Field>
                </Pair>
                <Pair>
                    <Duration
                        id="minutes_before"
                        label="Drive to the pick-up"
                        none="No time"
                        value={data.minutes_before}
                        onChange={(minutes) => setData('minutes_before', minutes)}
                        error={errors.minutes_before}
                    />
                    <Duration
                        id="minutes_after"
                        label="Drive home and rest after it"
                        none="No time"
                        value={data.minutes_after}
                        onChange={(minutes) => setData('minutes_after', minutes)}
                        error={errors.minutes_after}
                    />
                </Pair>
                {data.minutes !== '' && data.minutes_after !== '' && (
                    <p role="status" className="max-w-prose text-sm">
                        One ride keeps a van busy for {formatMinutes(inAll)}. Nobody else can book it in that time.
                    </p>
                )}
            </Section>
            <Section title="Rules">
                <Field
                    id="downpayment_percent"
                    label="Deposit, in percent of the price"
                    hint="100 means that guests pay everything when they book."
                    error={errors.downpayment_percent}
                >
                    <Input {...number('downpayment_percent', 100)} />
                </Field>
                <Field
                    id="free_days"
                    label="Free to cancel until this many days before"
                    hint="After that, cancelling costs the full price."
                    error={errors.free_days}
                >
                    <Input {...number('free_days', 30)} />
                </Field>
                <Field
                    id="booking_cutoff_hours"
                    label="Booking closes this many hours before the pick-up"
                    hint="Your team can always book later."
                    error={errors.booking_cutoff_hours}
                >
                    <Input {...number('booking_cutoff_hours', 720, 0)} />
                </Field>
            </Section>
            <Section title="On your site">
                <label className="flex min-h-11 max-w-prose items-start gap-3 text-sm">
                    <Checkbox
                        className="mt-0.5"
                        checked={data.is_offered}
                        onCheckedChange={(checked) => setData('is_offered', checked === true)}
                    />
                    <span className="grid gap-0.5">
                        <span className="font-medium">Guests can book this ride on your site</span>
                        <span className="text-muted-foreground">
                            {url ? (
                                <>
                                    Its page is{' '}
                                    <a href={url} className="wrap-break-word underline underline-offset-4">
                                        {url}
                                    </a>
                                </>
                            ) : (
                                'Turn it on when the price is right.'
                            )}
                        </span>
                    </span>
                </label>
                <p className="max-w-prose text-sm text-muted-foreground">
                    In the Philippines, a van that carries paying passengers needs a franchise from the LTFRB. Check
                    with them what your vans need.
                </p>
            </Section>
            <SaveBar
                label={ride ? 'Save' : 'Add ride'}
                processing={form.processing}
                error={form.hasErrors ? 'Check the marked fields.' : null}
            />
        </form>
    );
}

interface DurationProps {
    id: string;
    label: string;
    /** The words for no time at all, where that is possible. */
    none?: string;
    value: string;
    onChange: (minutes: string) => void;
    error?: string;
}

function Duration({ id, label, none, value, onChange, error }: DurationProps) {
    const isOdd = value !== '' && value !== '0' && !durations.includes(Number(value));

    return (
        <Field id={id} label={label} error={error}>
            <select
                id={id}
                required
                className={selectBox}
                aria-invalid={error ? true : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
            >
                <option value="">Choose one</option>
                {none && <option value="0">{none}</option>}
                {isOdd && <option value={value}>{formatMinutes(Number(value))}</option>}
                {durations.map((minutes) => (
                    <option key={minutes} value={minutes}>
                        {formatMinutes(minutes)}
                    </option>
                ))}
            </select>
        </Field>
    );
}
