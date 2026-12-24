import { useForm } from '@inertiajs/react';
import { Plus, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import { FeeList, FeeTable, feeError } from '@/components/fee-table';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { hasRoute, RouteMap } from '@/components/route-map';
import { type StopItem, StopList } from '@/components/stop-list';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { type ActivityLevel, activityLevels, describeActivity } from '@/lib/activity';
import { formatTime, HOME, inOrder, plural, zoneName } from '@/lib/format';
import { focusFirstError, splitWords, toSlug } from '@/lib/forms';
import { firstNumbers, mealNames } from '@/lib/route';
import type { DownpaymentType, Extra, FeeStep, LocalFee, Meal, TourPackage } from '@/types';

type ListItem<T> = T & { key: string };

type DayItem = ListItem<{ title: string; description: string; stops: StopItem[]; meals: Meal[]; stay: string }>;
type PickupItem = ListItem<{ name: string; minutes_before: string }>;
type FeeItem = ListItem<{ name: string; price_centavos: number | null; paid: LocalFee['paid'] }>;
type VideoItem = ListItem<{ title: string; url: string }>;
type ExtraItem = ListItem<{ name: string; price_centavos: number | null; per: Extra['per'] }>;

interface FormData {
    title: string;
    slug: string;
    summary: string;
    place: string;
    country: string;
    /** Whose clock the trip follows, for a country that has several. */
    time_zone: string;
    kinds: string;
    activity_level: ActivityLevel | null;
    highlights: string;
    good_for: string;
    not_for: string;
    videos: VideoItem[];
    itinerary: DayItem[];
    inclusions: string;
    exclusions: string;
    needs_waiver: boolean;
    check_in_info: string;
    briefing_info: string;
    meeting_point: string;
    pickup_places: PickupItem[];
    departure_time: string;
    arrival_time: string;
    after_trip_message: string;
    base_price_centavos: number | null;
    extra_rates: ListItem<{ name: string; price_centavos: number | null }>[];
    extras: ExtraItem[];
    local_fees: FeeItem[];
    downpayment_type: DownpaymentType;
    downpayment_percent: string;
    downpayment_centavos: number | null;
    non_refundable_centavos: number | null;
    cancellation_fees: FeeStep[] | null;
    min_pax: string;
    max_pax: string;
    booking_cutoff_hours: string;
    booking_opens_days: string;
    expected_when: string;
    decision_days: string;
    seo_title: string;
    seo_description: string;
    change_note: string;
    is_wording_only: boolean;
}

type TextField = {
    [Name in keyof FormData]: FormData[Name] extends string ? Name : never;
}[Exclude<keyof FormData, 'downpayment_type'>];

const downpaymentNames: Record<DownpaymentType, string> = {
    percent: 'A percentage of the price',
    fixed: 'A fixed amount per person',
    full: 'Full payment only',
};

let nextKey = 0;
const withKey = <T extends object>(item: T): ListItem<T> => ({ ...item, key: `item-${nextKey++}` });

const toLines = (text: string) =>
    text
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);

function initialData(tour?: TourPackage): FormData {
    return {
        title: tour?.title ?? '',
        slug: tour?.slug ?? '',
        summary: tour?.summary ?? '',
        place: tour?.place ?? '',
        country: tour?.country ?? HOME,
        time_zone: tour?.time_zone ?? '',
        kinds: (tour?.kinds ?? []).join(', '),
        activity_level: tour?.activity_level ?? null,
        highlights: (tour?.highlights ?? []).join('\n'),
        good_for: (tour?.good_for ?? []).join('\n'),
        not_for: (tour?.not_for ?? []).join('\n'),
        itinerary: (tour?.itinerary ?? []).map((day) =>
            withKey({
                title: day.title,
                description: day.description ?? '',
                stops: day.stops.map(withKey),
                meals: day.meals,
                stay: day.stay ?? '',
            }),
        ),
        inclusions: (tour?.inclusions ?? []).join('\n'),
        exclusions: (tour?.exclusions ?? []).join('\n'),
        needs_waiver: tour?.needs_waiver ?? false,
        check_in_info: tour?.check_in_info ?? '',
        briefing_info: tour?.briefing_info ?? '',
        meeting_point: tour?.meeting_point ?? '',
        pickup_places: (tour?.pickup_places ?? []).map(({ name, minutes_before }) =>
            withKey({ name, minutes_before: String(minutes_before) }),
        ),
        departure_time: tour?.departure_time ?? '',
        arrival_time: tour?.arrival_time ?? '',
        after_trip_message: tour?.after_trip_message ?? '',
        base_price_centavos: tour?.base_price_centavos ?? null,
        extra_rates: (tour?.extra_rates ?? []).map(withKey),
        videos: (tour?.videos ?? []).map(withKey),
        extras: (tour?.extras ?? []).map(withKey),
        local_fees: (tour?.local_fees ?? []).map(withKey),
        downpayment_type: tour?.downpayment_type ?? 'percent',
        downpayment_percent: String(tour?.downpayment_percent ?? 30),
        downpayment_centavos: tour?.downpayment_centavos ?? null,
        non_refundable_centavos: tour?.non_refundable_centavos ?? 0,
        cancellation_fees: tour?.cancellation_fees ?? null,
        min_pax: String(tour?.min_pax ?? 1),
        max_pax: String(tour?.max_pax ?? ''),
        booking_cutoff_hours: String(tour?.booking_cutoff_hours ?? 24),
        booking_opens_days: String(tour?.booking_opens_days ?? ''),
        expected_when: tour?.expected_when ?? '',
        decision_days: String(tour?.decision_days ?? 7),
        seo_title: tour?.seo_title ?? '',
        seo_description: tour?.seo_description ?? '',
        change_note: '',
        is_wording_only: false,
    };
}

const selectBox =
    'h-9 w-full rounded-md border border-input bg-card px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive sm:max-w-80 md:text-sm';

const clockNow = (zone: string) =>
    new Intl.DateTimeFormat('en-PH', { timeStyle: 'short', timeZone: zone }).format(new Date());

/** Whether guests who already booked would notice the difference on the day. */
function changesTheTrip(data: FormData, before: FormData): boolean {
    const trip = ({
        country,
        time_zone,
        itinerary,
        inclusions,
        exclusions,
        meeting_point,
        pickup_places,
        check_in_info,
    }: FormData) =>
        JSON.stringify([
            country,
            time_zone,
            itinerary.map(({ title, description, stops, meals, stay }) => [
                title.trim(),
                description.trim(),
                stops.map(({ name }) => name.trim()),
                meals,
                stay.trim(),
            ]),
            toLines(inclusions),
            toLines(exclusions),
            meeting_point.trim(),
            pickup_places.map(({ name, minutes_before }) => [name.trim(), Number(minutes_before)]),
            check_in_info.trim(),
        ]);

    return trip(data) !== trip(before);
}

/** The places and kinds that the company's packages have. */
export interface Labels {
    places: string[];
    kinds: string[];
}

interface Props {
    tour?: TourPackage;
    labels: Labels;
    /** Empty when the company runs all of its trips in one country. */
    countries: string[];
    /** The clocks of each of them. */
    timeZones: Record<string, string[]>;
    companyFees: FeeStep[];
    /** Bookings whose guests have to hear about a change to the trip. */
    affectedBookings?: number;
}

export function PackageForm({ tour, labels, countries, timeZones, companyFees, affectedBookings = 0 }: Props) {
    const form = useForm<FormData>(() => initialData(tour));
    const [slugEdited, setSlugEdited] = useState(tour !== undefined);
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    form.transform((data) => ({
        ...data,
        kinds: splitWords(data.kinds),
        highlights: toLines(data.highlights),
        good_for: toLines(data.good_for),
        not_for: toLines(data.not_for),
        itinerary: data.itinerary.map(({ title, description, stops, meals, stay }) => ({
            title,
            description,
            stops: stops.map(({ name, latitude, longitude }) => ({ name, latitude, longitude })),
            meals,
            stay,
        })),
        extra_rates: data.extra_rates.map(({ name, price_centavos }) => ({ name, price_centavos })),
        pickup_places: data.pickup_places.map(({ name, minutes_before }) => ({ name, minutes_before })),
        // Left out until someone chooses, because most countries have one clock...
        time_zone: data.time_zone || undefined,
        videos: data.videos.map(({ title, url }) => ({ title, url })),
        extras: data.extras.map(({ name, price_centavos, per }) => ({ name, price_centavos, per })),
        local_fees: data.local_fees.map(({ name, price_centavos, paid }) => ({ name, price_centavos, paid })),
        inclusions: toLines(data.inclusions),
        exclusions: toLines(data.exclusions),
        downpayment_percent: data.downpayment_type === 'percent' ? data.downpayment_percent : null,
        downpayment_centavos: data.downpayment_type === 'fixed' ? data.downpayment_centavos : null,
    }));

    const tellsGuests = affectedBookings > 0 && changesTheTrip(data, initialData(tour));

    const text = (name: TextField) => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    const setDay = (key: string, changes: Partial<DayItem>) =>
        setData(
            'itinerary',
            data.itinerary.map((day) => (day.key === key ? { ...day, ...changes } : day)),
        );
    const stops = useMemo(() => data.itinerary.flatMap((day) => day.stops), [data.itinerary]);
    const numbers = firstNumbers(data.itinerary);
    const zones = timeZones[data.country] ?? [];
    const [only] = zones;
    const zone = zones.length > 1 ? data.time_zone : only;
    const clock = zone ? `${zoneName(zone)}.` : 'The time there.';

    const listError = (name: string) =>
        errors[name] ?? Object.entries(errors).find(([key]) => key.startsWith(`${name}.`))?.[1];

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();

                if (tour) {
                    form.put(`/packages/${tour.id}`, {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => setData((data) => ({ ...data, change_note: '', is_wording_only: false })),
                    });
                } else {
                    form.post('/packages', { preserveScroll: true, onError: focusFirstError });
                }
            }}
        >
            <Section title="About the trip">
                <Field id="title" label="Title" error={errors.title}>
                    <Input
                        {...text('title')}
                        required
                        onChange={(event) => {
                            const title = event.target.value;
                            setData({ ...data, title, slug: slugEdited ? data.slug : toSlug(title) });
                        }}
                    />
                </Field>
                <Field
                    id="slug"
                    label="Web address"
                    hint="The last part of the page's link, such as bohol-day-tour. Use small letters, numbers and dashes."
                    error={errors.slug}
                >
                    <Input
                        {...text('slug')}
                        required
                        onChange={(event) => {
                            setSlugEdited(true);
                            setData('slug', event.target.value);
                        }}
                    />
                </Field>
                <Field id="summary" label="Summary" error={errors.summary}>
                    <Textarea {...text('summary')} rows={3} />
                </Field>
                {countries.length > 0 && (
                    <Field id="country" label="Country" error={errors.country}>
                        <select
                            id="country"
                            required
                            aria-invalid={errors.country ? true : undefined}
                            value={data.country}
                            onChange={(event) => setData({ ...data, country: event.target.value, time_zone: '' })}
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
                        label="Whose time the trip uses"
                        hint="This country has several clocks. Guests read the times of the trip on this one."
                        error={errors.time_zone}
                    >
                        <select
                            id="time_zone"
                            required
                            aria-invalid={errors.time_zone ? true : undefined}
                            value={data.time_zone}
                            onChange={(event) => setData('time_zone', event.target.value)}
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
                <Pair>
                    <Field
                        id="place"
                        label="Place (optional)"
                        hint="Where the trip goes, such as Bohol. Guests search by it."
                        error={errors.place}
                    >
                        <Input {...text('place')} maxLength={60} list="places" autoComplete="off" />
                        <datalist id="places">
                            {labels.places.map((place) => (
                                <option key={place} value={place} />
                            ))}
                        </datalist>
                    </Field>
                    <Field
                        id="kinds"
                        label="Kinds (optional)"
                        hint={
                            labels.kinds.length > 0
                                ? `Up to 5, with a comma between them. Your packages have ${labels.kinds.join(', ')}.`
                                : 'Up to 5, with a comma between them, such as Diving, For families.'
                        }
                        error={listError('kinds')}
                    >
                        <Input {...text('kinds')} aria-invalid={listError('kinds') ? true : undefined} />
                    </Field>
                </Pair>
                <Field
                    id="activity_level"
                    label="Activity level (optional)"
                    hint={
                        data.activity_level
                            ? `Guests read: ${describeActivity(data.activity_level).description}`
                            : 'How much the trip asks of guests, in five steps. It shows on your site.'
                    }
                    error={errors.activity_level}
                >
                    <Select
                        value={data.activity_level ?? 'none'}
                        onValueChange={(level) =>
                            setData('activity_level', level === 'none' ? null : (level as ActivityLevel))
                        }
                    >
                        <SelectTrigger id="activity_level" className="w-full sm:max-w-80">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="none">Don't show one</SelectItem>
                            {activityLevels.map(({ id, name }, index) => (
                                <SelectItem key={id} value={id}>
                                    {index + 1}. {name}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field
                    id="highlights"
                    label="Highlights (optional)"
                    hint="The best moments of the trip, up to 6. One per line, and short."
                    error={listError('highlights')}
                >
                    <Textarea
                        {...text('highlights')}
                        rows={4}
                        aria-invalid={listError('highlights') ? true : undefined}
                    />
                </Field>
                <VideoFields
                    videos={data.videos}
                    errors={errors}
                    onChange={(videos) => setData('videos', videos)}
                    onAdd={() =>
                        setData('videos', [...data.videos, withKey<Omit<VideoItem, 'key'>>({ title: '', url: '' })])
                    }
                />
                <Pair>
                    <Field
                        id="good_for"
                        label="Good for (optional)"
                        hint="Who enjoys this trip, up to 6. One per line."
                        error={listError('good_for')}
                    >
                        <Textarea
                            {...text('good_for')}
                            rows={4}
                            aria-invalid={listError('good_for') ? true : undefined}
                        />
                    </Field>
                    <Field
                        id="not_for"
                        label="Not for (optional)"
                        hint="Who should choose another trip, up to 6. One per line, such as Children under 7."
                        error={listError('not_for')}
                    >
                        <Textarea
                            {...text('not_for')}
                            rows={4}
                            aria-invalid={listError('not_for') ? true : undefined}
                        />
                    </Field>
                </Pair>
            </Section>

            <Section title="Itinerary">
                {data.itinerary.map((day, index) => (
                    <fieldset key={day.key} className="grid gap-3 rounded-lg border bg-card p-4">
                        <legend className="sr-only">Day {index + 1}</legend>
                        <div className="flex items-center justify-between">
                            <span className="text-sm font-medium">Day {index + 1}</span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                aria-label={`Remove day ${index + 1}`}
                                onClick={() =>
                                    setData(
                                        'itinerary',
                                        data.itinerary.filter((item) => item.key !== day.key),
                                    )
                                }
                            >
                                <X />
                            </Button>
                        </div>
                        <Field id={`${day.key}-title`} label="Title" error={errors[`itinerary.${index}.title`]}>
                            <Input
                                id={`${day.key}-title`}
                                aria-invalid={errors[`itinerary.${index}.title`] ? true : undefined}
                                required
                                value={day.title}
                                onChange={(event) => setDay(day.key, { title: event.target.value })}
                            />
                        </Field>
                        <Field
                            id={`${day.key}-description`}
                            label="What happens"
                            error={errors[`itinerary.${index}.description`]}
                        >
                            <Textarea
                                id={`${day.key}-description`}
                                rows={3}
                                value={day.description}
                                onChange={(event) => setDay(day.key, { description: event.target.value })}
                            />
                        </Field>
                        <StopList
                            country={data.country}
                            day={index + 1}
                            firstNumber={numbers[index] ?? 1}
                            stops={day.stops}
                            onChange={(stops) => setDay(day.key, { stops })}
                            withKey={withKey}
                            errorOf={(field) => errors[`itinerary.${index}.${field}`]}
                        />
                        <Pair>
                            <fieldset className="grid content-start gap-2">
                                <legend className="mb-2 text-sm leading-none font-medium">Meals in the price</legend>
                                <div className="flex min-h-9 flex-wrap items-center gap-x-5 gap-y-2">
                                    {(Object.keys(mealNames) as Meal[]).map((meal) => (
                                        <Label key={meal} className="font-normal">
                                            <Checkbox
                                                checked={day.meals.includes(meal)}
                                                onCheckedChange={(isChecked) =>
                                                    setDay(day.key, {
                                                        meals: (Object.keys(mealNames) as Meal[]).filter((other) =>
                                                            other === meal ? isChecked : day.meals.includes(other),
                                                        ),
                                                    })
                                                }
                                            />
                                            {mealNames[meal]}
                                        </Label>
                                    ))}
                                </div>
                            </fieldset>
                            <Field
                                id={`${day.key}-stay`}
                                label="Where guests sleep (optional)"
                                hint="Such as Beach inn in Anda. Leave it empty when they go home that day."
                                error={errors[`itinerary.${index}.stay`]}
                            >
                                <Input
                                    id={`${day.key}-stay`}
                                    aria-invalid={errors[`itinerary.${index}.stay`] ? true : undefined}
                                    maxLength={100}
                                    list="stays"
                                    autoComplete="off"
                                    value={day.stay}
                                    onChange={(event) => setDay(day.key, { stay: event.target.value })}
                                />
                            </Field>
                        </Pair>
                    </fieldset>
                ))}
                <datalist id="stays">
                    {[...new Set(data.itinerary.map(({ stay }) => stay.trim()).filter(Boolean))].map((stay) => (
                        <option key={stay} value={stay} />
                    ))}
                </datalist>
                <FieldError message={errors.itinerary} />
                <AddButton
                    label="Add a day"
                    onClick={() =>
                        setData('itinerary', [
                            ...data.itinerary,
                            withKey({ title: '', description: '', stops: [], meals: [], stay: '' }),
                        ])
                    }
                />
                {hasRoute(stops) && (
                    <div className="grid gap-2">
                        <h3 className="text-sm font-medium">The map that guests see</h3>
                        <div className="site bg-transparent!">
                            <RouteMap country={data.country} stops={stops} isLow={data.itinerary.length === 1} />
                        </div>
                    </div>
                )}
                <Pair>
                    <Field id="inclusions" label="Included" hint="One per line." error={listError('inclusions')}>
                        <Textarea {...text('inclusions')} rows={5} />
                    </Field>
                    <Field id="exclusions" label="Not included" hint="One per line." error={listError('exclusions')}>
                        <Textarea {...text('exclusions')} rows={5} />
                    </Field>
                </Pair>
            </Section>

            <Section title="On the day">
                <Field id="meeting_point" label="Meeting point" error={errors.meeting_point}>
                    <Input {...text('meeting_point')} />
                </Field>
                <Pair>
                    <Field id="departure_time" label="Departure time" hint={clock} error={errors.departure_time}>
                        <Input {...text('departure_time')} type="time" />
                    </Field>
                    <Field id="arrival_time" label="Return time" hint={clock} error={errors.arrival_time}>
                        <Input {...text('arrival_time')} type="time" />
                    </Field>
                </Pair>
                <PickupFields
                    places={data.pickup_places}
                    departureTime={data.departure_time}
                    errors={errors}
                    onChange={(places) => setData('pickup_places', places)}
                    onAdd={() =>
                        setData('pickup_places', [...data.pickup_places, withKey({ name: '', minutes_before: '' })])
                    }
                />
                <div>
                    <Label className="min-h-11 gap-3 font-normal">
                        <Checkbox
                            checked={data.needs_waiver}
                            onCheckedChange={(checked) => setData('needs_waiver', checked === true)}
                        />
                        Every guest signs our waiver before the trip
                    </Label>
                    <p className="max-w-prose text-xs text-muted-foreground">
                        The words are in Settings, under Terms and cancellation fees. Guests sign on their phone.
                    </p>
                </div>
                <Field id="check_in_info" label="Check-in information" error={errors.check_in_info}>
                    <Textarea {...text('check_in_info')} rows={3} />
                </Field>
                <Field id="briefing_info" label="Briefing information" error={errors.briefing_info}>
                    <Textarea {...text('briefing_info')} rows={3} />
                </Field>
                <Field
                    id="after_trip_message"
                    label="Message for when they are back"
                    hint="Such as the restaurant where everyone meets tonight. We email it on the last day, at the return time or at 4 PM, and never later than 6 PM. Leave it empty to send nothing."
                    error={errors.after_trip_message}
                >
                    <Textarea {...text('after_trip_message')} rows={3} maxLength={2000} />
                </Field>
            </Section>

            <Section title="Price and payment">
                <Pair>
                    <Field id="base_price_centavos" label="Price per person" error={errors.base_price_centavos}>
                        <MoneyInput
                            id="base_price_centavos"
                            aria-invalid={errors.base_price_centavos ? true : undefined}
                            required
                            centavos={data.base_price_centavos}
                            onCentavosChange={(amount) => setData('base_price_centavos', amount)}
                        />
                    </Field>
                    <Field
                        id="non_refundable_centavos"
                        label="Minimum non-refundable amount"
                        hint="Per person, for costs you can't get back. Use 0 if there are none."
                        error={errors.non_refundable_centavos}
                    >
                        <MoneyInput
                            id="non_refundable_centavos"
                            aria-invalid={errors.non_refundable_centavos ? true : undefined}
                            required
                            centavos={data.non_refundable_centavos}
                            onCentavosChange={(amount) => setData('non_refundable_centavos', amount)}
                        />
                    </Field>
                    <Field id="downpayment_type" label="Downpayment" error={errors.downpayment_type}>
                        <Select
                            value={data.downpayment_type}
                            onValueChange={(type) => setData('downpayment_type', type as DownpaymentType)}
                        >
                            <SelectTrigger id="downpayment_type" className="w-full">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                {Object.entries(downpaymentNames).map(([type, label]) => (
                                    <SelectItem key={type} value={type}>
                                        {label}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </Field>
                    {data.downpayment_type === 'percent' && (
                        <Field
                            id="downpayment_percent"
                            label="Downpayment percentage"
                            error={errors.downpayment_percent}
                        >
                            <Input {...text('downpayment_percent')} type="number" min={1} max={99} required />
                        </Field>
                    )}
                    {data.downpayment_type === 'fixed' && (
                        <Field id="downpayment_centavos" label="Downpayment amount" error={errors.downpayment_centavos}>
                            <MoneyInput
                                id="downpayment_centavos"
                                aria-invalid={errors.downpayment_centavos ? true : undefined}
                                required
                                centavos={data.downpayment_centavos}
                                onCentavosChange={(amount) => setData('downpayment_centavos', amount)}
                            />
                        </Field>
                    )}
                </Pair>
                <div className="grid gap-3">
                    <div>
                        <p className="text-sm font-medium">Extra rates</p>
                        <p className="text-xs text-muted-foreground">
                            Optional. Everyone pays the price above unless you add a rate, such as child or senior.
                        </p>
                    </div>
                    {data.extra_rates.map((rate, index) => (
                        <div key={rate.key} className="grid gap-1">
                            <div className="flex items-end gap-2">
                                <div className="grid flex-1 gap-2">
                                    <Label htmlFor={`${rate.key}-name`}>Rate name</Label>
                                    <Input
                                        id={`${rate.key}-name`}
                                        aria-invalid={errors[`extra_rates.${index}.name`] ? true : undefined}
                                        required
                                        value={rate.name}
                                        onChange={(event) =>
                                            setData(
                                                'extra_rates',
                                                data.extra_rates.map((item) =>
                                                    item.key === rate.key
                                                        ? { ...item, name: event.target.value }
                                                        : item,
                                                ),
                                            )
                                        }
                                    />
                                </div>
                                <div className="grid flex-1 gap-2">
                                    <Label htmlFor={`${rate.key}-price`}>Price per person</Label>
                                    <MoneyInput
                                        id={`${rate.key}-price`}
                                        aria-invalid={errors[`extra_rates.${index}.price_centavos`] ? true : undefined}
                                        required
                                        centavos={rate.price_centavos}
                                        onCentavosChange={(price_centavos) =>
                                            setData(
                                                'extra_rates',
                                                data.extra_rates.map((item) =>
                                                    item.key === rate.key ? { ...item, price_centavos } : item,
                                                ),
                                            )
                                        }
                                    />
                                </div>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={`Remove rate ${index + 1}`}
                                    onClick={() =>
                                        setData(
                                            'extra_rates',
                                            data.extra_rates.filter((item) => item.key !== rate.key),
                                        )
                                    }
                                >
                                    <X />
                                </Button>
                            </div>
                            <FieldError
                                message={
                                    errors[`extra_rates.${index}.name`] ?? errors[`extra_rates.${index}.price_centavos`]
                                }
                            />
                        </div>
                    ))}
                    <FieldError message={errors.extra_rates} />
                    <AddButton
                        label="Add a rate"
                        onClick={() =>
                            setData('extra_rates', [...data.extra_rates, withKey({ name: '', price_centavos: null })])
                        }
                    />
                </div>
                <ExtrasFields
                    extras={data.extras}
                    errors={errors}
                    onChange={(extras) => setData('extras', extras)}
                    onAdd={() =>
                        setData('extras', [
                            ...data.extras,
                            withKey<Omit<ExtraItem, 'key'>>({ name: '', price_centavos: null, per: 'guest' }),
                        ])
                    }
                />
                <LocalFeesFields
                    fees={data.local_fees}
                    errors={errors}
                    onChange={(fees) => setData('local_fees', fees)}
                    onAdd={() =>
                        setData('local_fees', [
                            ...data.local_fees,
                            withKey<Omit<FeeItem, 'key'>>({ name: '', price_centavos: null, paid: 'in_price' }),
                        ])
                    }
                />
                <Field id="fee_source" label="Cancellation fees">
                    <Select
                        value={data.cancellation_fees ? 'own' : 'company'}
                        onValueChange={(source) => setData('cancellation_fees', source === 'own' ? companyFees : null)}
                    >
                        <SelectTrigger id="fee_source" className="w-full sm:max-w-80">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="company">The company's, from Settings</SelectItem>
                            <SelectItem value="own">This package has its own</SelectItem>
                        </SelectContent>
                    </Select>
                </Field>
                {data.cancellation_fees ? (
                    <FeeTable
                        steps={data.cancellation_fees}
                        onChange={(steps) => setData('cancellation_fees', steps)}
                        error={feeError(errors)}
                    />
                ) : (
                    <FeeList steps={companyFees} />
                )}
            </Section>

            <Section title="Guests and booking dates">
                <Pair>
                    <Field
                        id="min_pax"
                        label="Minimum guests"
                        hint="Below this, you decide whether the trip runs."
                        error={errors.min_pax}
                    >
                        <Input {...text('min_pax')} type="number" min={1} required />
                    </Field>
                    <Field id="max_pax" label="Maximum guests" error={errors.max_pax}>
                        <Input {...text('max_pax')} type="number" min={1} required />
                    </Field>
                    <Field
                        id="booking_opens_days"
                        label="Booking opens"
                        hint="Days before departure when guests can start to book, such as 30. Leave it empty for at once."
                        error={errors.booking_opens_days}
                    >
                        <Input {...text('booking_opens_days')} type="number" min={1} max={365} />
                    </Field>
                    <Field
                        id="booking_cutoff_hours"
                        label="Booking cutoff"
                        hint="Hours before departure when bookings close."
                        error={errors.booking_cutoff_hours}
                    >
                        <Input {...text('booking_cutoff_hours')} type="number" min={0} required />
                    </Field>
                    <Field
                        id="decision_days"
                        label="Decision date"
                        hint="Days before departure when you decide on a trip that hasn't reached its minimum."
                        error={errors.decision_days}
                    >
                        <Input {...text('decision_days')} type="number" min={0} required />
                    </Field>
                </Pair>
                <Field
                    id="expected_when"
                    label="No date yet?"
                    hint="Say when you plan it, such as March 2027. Your first page then shows the trip under Coming later, and people can ask to hear the date."
                    error={errors.expected_when}
                >
                    <Input {...text('expected_when')} maxLength={60} className="max-w-sm" />
                </Field>
            </Section>

            <Section title="Search engines">
                <Field
                    id="seo_title"
                    label="Search title"
                    hint="Leave blank to use the package title."
                    error={errors.seo_title}
                >
                    <Input {...text('seo_title')} maxLength={70} />
                </Field>
                <Field
                    id="seo_description"
                    label="Search description"
                    hint="Leave blank to use the summary."
                    error={errors.seo_description}
                >
                    <Textarea {...text('seo_description')} rows={2} maxLength={320} />
                </Field>
            </Section>

            {tellsGuests && (
                <Section title="Tell your guests">
                    {!data.is_wording_only && (
                        <Field
                            id="change_note"
                            label="What changed about the trip"
                            hint={`${plural(affectedBookings, 'booking')} on a coming departure will get this by email when you save.`}
                            error={errors.change_note}
                        >
                            <Textarea {...text('change_note')} rows={4} maxLength={2000} required />
                        </Field>
                    )}
                    <Label className="min-h-11 gap-3 font-normal">
                        <Checkbox
                            checked={data.is_wording_only}
                            onCheckedChange={(checked) => setData('is_wording_only', checked === true)}
                        />
                        I only fixed the wording, so don&apos;t email anyone
                    </Label>
                </Section>
            )}

            <SaveBar
                label={tour ? 'Save changes' : 'Save as draft'}
                processing={form.processing}
                error={form.hasErrors ? (errors.status ?? 'Not saved. Please fix the fields marked in red.') : null}
            />
        </form>
    );
}

function AddButton({ label, onClick }: { label: string; onClick: () => void }) {
    return (
        <div>
            <Button type="button" variant="outline" size="sm" onClick={onClick}>
                <Plus />
                {label}
            </Button>
        </div>
    );
}

interface PickupProps {
    places: PickupItem[];
    /** When the trip leaves, such as 08:00. */
    departureTime: string;
    errors: Record<string, string | undefined>;
    onChange: (places: PickupItem[]) => void;
    onAdd: () => void;
}

/** Where the van stops for guests before the trip. */
function PickupFields({ places, departureTime, errors, onChange, onAdd }: PickupProps) {
    const change = (key: string, changes: Partial<PickupItem>) =>
        onChange(places.map((item) => (item.key === key ? { ...item, ...changes } : item)));

    return (
        <div className="grid gap-3">
            <div>
                <p className="text-sm font-medium">Pick-up places</p>
                <p className="text-xs text-muted-foreground">
                    Optional. Guests choose one when they book, or come to the meeting point. The time moves along when
                    a date leaves earlier or later.
                </p>
            </div>
            {places.map(({ key, name, minutes_before }, index) => {
                const error = (field: string) => errors[`pickup_places.${index}.${field}`];
                const time = timeBefore(departureTime, minutes_before);

                return (
                    <div key={key} className="grid gap-1">
                        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_auto]">
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-name`}>Pick-up place</Label>
                                <Input
                                    id={`${key}-name`}
                                    aria-invalid={error('name') ? true : undefined}
                                    required
                                    maxLength={100}
                                    value={name}
                                    onChange={(event) => change(key, { name: event.target.value })}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor={`${key}-minutes`}>Minutes before the trip leaves</Label>
                                <Input
                                    id={`${key}-minutes`}
                                    type="number"
                                    min={0}
                                    max={720}
                                    aria-invalid={error('minutes_before') ? true : undefined}
                                    aria-describedby={time ? `${key}-time` : undefined}
                                    required
                                    value={minutes_before}
                                    onChange={(event) => change(key, { minutes_before: event.target.value })}
                                />
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                aria-label={`Remove pick-up place ${index + 1}`}
                                onClick={() => onChange(places.filter((item) => item.key !== key))}
                            >
                                <X />
                            </Button>
                        </div>
                        {time && (
                            <p id={`${key}-time`} className="text-xs text-muted-foreground">
                                Guests wait at {time}.
                            </p>
                        )}
                        <FieldError message={error('name') ?? error('minutes_before')} />
                    </div>
                );
            })}
            <FieldError message={errors.pickup_places} />
            <AddButton label="Add a pick-up place" onClick={onAdd} />
        </div>
    );
}

/** The clock so many minutes before a time such as 08:00, or nothing while either is empty. */
function timeBefore(time: string, minutes: string): string | null {
    const [hour, minute] = time.split(':').map(Number);

    if (minute === undefined || minutes === '') {
        return null;
    }

    const day = 24 * 60;
    const at = (hour * 60 + minute - Number(minutes) + day) % day;

    return formatTime(`${String(Math.floor(at / 60)).padStart(2, '0')}:${String(at % 60).padStart(2, '0')}`);
}

interface ExtrasProps {
    extras: ExtraItem[];
    errors: Record<string, string | undefined>;
    onChange: (extras: ExtraItem[]) => void;
    onAdd: () => void;
}

interface VideoProps {
    videos: VideoItem[];
    errors: Record<string, string | undefined>;
    onChange: (videos: VideoItem[]) => void;
    onAdd: () => void;
}

function VideoFields({ videos, errors, onChange, onAdd }: VideoProps) {
    const change = (key: string, changes: Partial<VideoItem>) =>
        onChange(videos.map((item) => (item.key === key ? { ...item, ...changes } : item)));

    return (
        <div className="grid gap-3">
            <div>
                <p className="text-sm font-medium">Videos (optional)</p>
                <p className="text-xs text-muted-foreground">
                    Up to 4, from YouTube or Vimeo. A video starts only when a guest presses it.
                </p>
            </div>
            {videos.map(({ key, title, url }, index) => {
                const error = (field: string) => errors[`videos.${index}.${field}`];

                return (
                    <div key={key} className="grid gap-1">
                        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_auto]">
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-url`}>Link of the video</Label>
                                <Input
                                    id={`${key}-url`}
                                    inputMode="url"
                                    autoComplete="off"
                                    aria-invalid={error('url') ? true : undefined}
                                    required
                                    maxLength={300}
                                    value={url}
                                    onChange={(event) => change(key, { url: event.target.value })}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor={`${key}-title`}>Title of the video</Label>
                                <Input
                                    id={`${key}-title`}
                                    aria-invalid={error('title') ? true : undefined}
                                    required
                                    maxLength={80}
                                    value={title}
                                    onChange={(event) => change(key, { title: event.target.value })}
                                />
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                aria-label={`Remove video ${index + 1}`}
                                onClick={() => onChange(videos.filter((item) => item.key !== key))}
                            >
                                <X />
                            </Button>
                        </div>
                        <FieldError message={error('url') ?? error('title')} />
                    </div>
                );
            })}
            <FieldError message={errors.videos} />
            {videos.length < 4 && <AddButton label="Add a video" onClick={onAdd} />}
        </div>
    );
}

/** What guests can add to the trip for a price. */
function ExtrasFields({ extras, errors, onChange, onAdd }: ExtrasProps) {
    const change = (key: string, changes: Partial<ExtraItem>) =>
        onChange(extras.map((item) => (item.key === key ? { ...item, ...changes } : item)));

    return (
        <div className="grid gap-3">
            <div>
                <p className="text-sm font-medium">Extras</p>
                <p className="text-xs text-muted-foreground">
                    Optional. What guests can add for a price, such as a kayak or a private boat. Discounts don't apply
                    to these.
                </p>
            </div>
            {extras.map(({ key, name, price_centavos, per }, index) => {
                const error = (field: string) => errors[`extras.${index}.${field}`];

                return (
                    <div key={key} className="grid gap-1">
                        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_auto]">
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-name`}>Extra</Label>
                                <Input
                                    id={`${key}-name`}
                                    aria-invalid={error('name') ? true : undefined}
                                    required
                                    maxLength={60}
                                    value={name}
                                    onChange={(event) => change(key, { name: event.target.value })}
                                />
                            </div>
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-price`}>Price of the extra</Label>
                                <MoneyInput
                                    id={`${key}-price`}
                                    aria-invalid={error('price_centavos') ? true : undefined}
                                    required
                                    centavos={price_centavos}
                                    onCentavosChange={(price_centavos) => change(key, { price_centavos })}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor={`${key}-per`}>For</Label>
                                <Select value={per} onValueChange={(per) => change(key, { per: per as Extra['per'] })}>
                                    <SelectTrigger id={`${key}-per`} className="w-full">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="guest">One guest</SelectItem>
                                        <SelectItem value="booking">The whole booking</SelectItem>
                                    </SelectContent>
                                </Select>
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                aria-label={`Remove extra ${index + 1}`}
                                onClick={() => onChange(extras.filter((item) => item.key !== key))}
                            >
                                <X />
                            </Button>
                        </div>
                        <FieldError message={error('name') ?? error('price_centavos') ?? error('per')} />
                    </div>
                );
            })}
            <FieldError message={errors.extras} />
            <AddButton label="Add an extra" onClick={onAdd} />
        </div>
    );
}

interface LocalFeesProps {
    fees: FeeItem[];
    errors: Record<string, string | undefined>;
    onChange: (fees: FeeItem[]) => void;
    onAdd: () => void;
}

function LocalFeesFields({ fees, errors, onChange, onAdd }: LocalFeesProps) {
    const change = (key: string, changes: Partial<FeeItem>) =>
        onChange(fees.map((item) => (item.key === key ? { ...item, ...changes } : item)));

    return (
        <div className="grid gap-3">
            <div>
                <p className="text-sm font-medium">Government and port fees</p>
                <p className="text-xs text-muted-foreground">
                    Optional. What each guest pays to someone else, such as an environmental or terminal fee. Guests see
                    it before they book, and your reports keep it apart from what you earn.
                </p>
            </div>
            {fees.map(({ key, name, price_centavos, paid }, index) => {
                const error = (field: string) => errors[`local_fees.${index}.${field}`];

                return (
                    <div key={key} className="grid gap-1">
                        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_auto]">
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-name`}>Fee</Label>
                                <Input
                                    id={`${key}-name`}
                                    aria-invalid={error('name') ? true : undefined}
                                    required
                                    maxLength={60}
                                    value={name}
                                    onChange={(event) => change(key, { name: event.target.value })}
                                />
                            </div>
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-price`}>Amount for each guest</Label>
                                <MoneyInput
                                    id={`${key}-price`}
                                    aria-invalid={error('price_centavos') ? true : undefined}
                                    required
                                    centavos={price_centavos}
                                    onCentavosChange={(price_centavos) => change(key, { price_centavos })}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor={`${key}-paid`}>Paid</Label>
                                <Select
                                    value={paid}
                                    onValueChange={(paid) => change(key, { paid: paid as LocalFee['paid'] })}
                                >
                                    <SelectTrigger id={`${key}-paid`} className="w-full">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="in_price">In your price</SelectItem>
                                        <SelectItem value="on_the_day">On the day, there</SelectItem>
                                    </SelectContent>
                                </Select>
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                aria-label={`Remove fee ${index + 1}`}
                                onClick={() => onChange(fees.filter((item) => item.key !== key))}
                            >
                                <X />
                            </Button>
                        </div>
                        <FieldError message={error('name') ?? error('price_centavos') ?? error('paid')} />
                    </div>
                );
            })}
            <FieldError message={errors.local_fees} />
            <AddButton label="Add a fee" onClick={onAdd} />
        </div>
    );
}
