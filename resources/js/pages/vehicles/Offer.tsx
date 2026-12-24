import { Link, useForm } from '@inertiajs/react';
import { Plus, X } from 'lucide-react';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { PhotoSection } from '@/components/photo-section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { VideoFields, videoItems, videoLinks } from '@/components/video-fields';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { PackagePhoto, Vehicle } from '@/types';

interface PackageOption {
    id: number;
    title: string;
    days: number;
    is_published: boolean;
    /** How many guests can come. Nothing when nobody can sleep on board. */
    most: number | null;
}

interface TripPrice {
    tour_package_id: number;
    price_centavos: number;
    included_guests: number;
    extra_guest_centavos: number;
}

interface TripItem {
    tour_package_id: string;
    price_centavos: number | null;
    included_guests: string;
    extra_guest_centavos: number | null;
    /** Tells the rows apart while someone changes them. */
    key: string;
}

interface Props {
    vehicle: Vehicle;
    photos: PackagePhoto[];
    trips: TripPrice[];
    packages: PackageOption[];
    /** The boat's page, while guests can book it. */
    url: string | null;
}

let nextKey = 0;

export default function Offer({ vehicle, photos, trips, packages, url }: Props) {
    const form = useForm({
        is_offered: vehicle.is_offered,
        description: vehicle.description ?? '',
        length: vehicle.length ?? '',
        cabins: vehicle.cabins?.toString() ?? '',
        overnight_guests: vehicle.overnight_guests?.toString() ?? '',
        videos: videoItems(vehicle.videos),
        trips: trips.map((trip): TripItem => ({
            tour_package_id: String(trip.tour_package_id),
            price_centavos: trip.price_centavos,
            included_guests: String(trip.included_guests),
            extra_guest_centavos: trip.extra_guest_centavos,
            key: `trip-${nextKey++}`,
        })),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <PortalLayout
            title={`Whole boat: ${vehicle.name}`}
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={`/vehicles/${vehicle.id}/days`}>Days</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/vehicles">Back to vans and boats</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose text-muted-foreground">
                One group books this boat for only themselves: they choose a trip and a free day, and pay the deposit.
                Your cancellation rules, emails and tickets work as for every trip.
            </p>
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.transform((values) => ({
                        ...values,
                        videos: videoLinks(values.videos),
                        trips: values.trips.map(
                            ({ tour_package_id, price_centavos, included_guests, extra_guest_centavos }) => ({
                                tour_package_id,
                                price_centavos,
                                included_guests,
                                extra_guest_centavos,
                            }),
                        ),
                    }));
                    form.put(`/vehicles/${vehicle.id}/offer`, { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="On your site">
                    <label className="flex min-h-11 max-w-prose items-start gap-3 text-sm">
                        <Checkbox
                            className="mt-0.5"
                            checked={data.is_offered}
                            onCheckedChange={(checked) => setData('is_offered', checked === true)}
                        />
                        <span className="grid gap-0.5">
                            <span className="font-medium">Guests can book this boat on your site</span>
                            <span className="text-muted-foreground">
                                {url ? (
                                    <>
                                        Its page is{' '}
                                        <a href={url} className="wrap-break-word underline underline-offset-4">
                                            {url}
                                        </a>
                                    </>
                                ) : (
                                    'Turn it on when the prices and photos are ready.'
                                )}
                            </span>
                        </span>
                    </label>
                </Section>
                <Section title="Trips and prices">
                    <TripFields
                        trips={data.trips}
                        packages={packages}
                        seats={vehicle.seats}
                        errors={errors}
                        onChange={(items) => setData('trips', items)}
                    />
                </Section>
                <Section title="About the boat">
                    <Pair>
                        <Field
                            id="overnight_guests"
                            label="Guests who can sleep on board (optional)"
                            hint={`For trips of more than one day. On a day trip, all ${vehicle.seats} can come.`}
                            error={errors.overnight_guests}
                        >
                            <Input
                                id="overnight_guests"
                                type="number"
                                inputMode="numeric"
                                min={1}
                                max={1000}
                                aria-invalid={errors.overnight_guests ? true : undefined}
                                value={data.overnight_guests}
                                onChange={(event) => setData('overnight_guests', event.target.value)}
                            />
                        </Field>
                        <Field id="cabins" label="Cabins (optional)" error={errors.cabins}>
                            <Input
                                id="cabins"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                max={100}
                                aria-invalid={errors.cabins ? true : undefined}
                                value={data.cabins}
                                onChange={(event) => setData('cabins', event.target.value)}
                            />
                        </Field>
                    </Pair>
                    <Field id="length" label="Length (optional)" hint="Such as 18 meters." error={errors.length}>
                        <Input
                            id="length"
                            maxLength={40}
                            className="sm:max-w-64"
                            aria-invalid={errors.length ? true : undefined}
                            value={data.length}
                            onChange={(event) => setData('length', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="description"
                        label="Description (optional)"
                        hint="What guests find on board, such as a sun deck, a toilet, a kitchen and the crew."
                        error={errors.description}
                    >
                        <Textarea
                            id="description"
                            rows={6}
                            maxLength={5000}
                            aria-invalid={errors.description ? true : undefined}
                            value={data.description}
                            onChange={(event) => setData('description', event.target.value)}
                        />
                    </Field>
                    <VideoFields
                        videos={data.videos}
                        errors={errors}
                        onChange={(videos) => setData('videos', videos)}
                    />
                </Section>
                <SaveBar
                    label="Save"
                    processing={form.processing}
                    error={form.hasErrors ? 'Check the marked fields.' : null}
                />
            </form>
            <PhotoSection photos={photos} addTo={`/vehicles/${vehicle.id}/photos`} base="/boat-photos" />
        </PortalLayout>
    );
}

interface TripFieldsProps {
    trips: TripItem[];
    packages: PackageOption[];
    /** How many guests can come for a day. */
    seats: number;
    errors: Record<string, string | undefined>;
    onChange: (trips: TripItem[]) => void;
}

/** One price for the whole boat on each trip, and what each guest above it pays. */
function TripFields({ trips, packages, seats, errors, onChange }: TripFieldsProps) {
    const change = (key: string, changes: Partial<TripItem>) =>
        onChange(trips.map((trip) => (trip.key === key ? { ...trip, ...changes } : trip)));

    if (packages.length === 0) {
        return (
            <p>
                <Link href="/packages/create" className="underline underline-offset-4">
                    Add a package
                </Link>{' '}
                first. A boat sails your own trips.
            </p>
        );
    }

    return (
        <div className="grid gap-5">
            {trips.map((trip, index) => {
                const error = (field: string) => errors[`trips.${index}.${field}`];
                const chosen = packages.find(({ id }) => String(id) === trip.tour_package_id);
                const id = (field: string) => `trips.${index}.${field}`;

                return (
                    <fieldset key={trip.key} className="grid gap-4 rounded-lg border bg-card p-4">
                        <legend className="sr-only">Trip {index + 1}</legend>
                        <div className="flex items-start gap-2">
                            <div className="min-w-0 flex-1">
                                <Field id={id('tour_package_id')} label="Trip" error={error('tour_package_id')}>
                                    <Select
                                        value={trip.tour_package_id}
                                        onValueChange={(value) => change(trip.key, { tour_package_id: value })}
                                    >
                                        <SelectTrigger
                                            id={id('tour_package_id')}
                                            className="w-full"
                                            aria-invalid={error('tour_package_id') ? true : undefined}
                                        >
                                            <SelectValue placeholder="Choose one of your packages" />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {packages.map(({ id, title, days }) => (
                                                <SelectItem key={id} value={String(id)}>
                                                    {title}, {plural(days, 'day')}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </Field>
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                className="mt-6"
                                aria-label={`Remove trip ${index + 1}`}
                                onClick={() => onChange(trips.filter(({ key }) => key !== trip.key))}
                            >
                                <X />
                            </Button>
                        </div>
                        {chosen && !chosen.is_published && (
                            <p className="text-sm">Guests see this trip once you publish its package.</p>
                        )}
                        <div className="grid gap-4 sm:grid-cols-3">
                            <Field id={id('price_centavos')} label="Price of the boat" error={error('price_centavos')}>
                                <MoneyInput
                                    id={id('price_centavos')}
                                    required
                                    aria-invalid={error('price_centavos') ? true : undefined}
                                    centavos={trip.price_centavos}
                                    onCentavosChange={(price_centavos) => change(trip.key, { price_centavos })}
                                />
                            </Field>
                            <Field
                                id={id('included_guests')}
                                label="Guests in that price"
                                error={error('included_guests')}
                            >
                                <Input
                                    id={id('included_guests')}
                                    type="number"
                                    inputMode="numeric"
                                    min={1}
                                    max={chosen?.most ?? seats}
                                    required
                                    aria-invalid={error('included_guests') ? true : undefined}
                                    value={trip.included_guests}
                                    onChange={(event) => change(trip.key, { included_guests: event.target.value })}
                                />
                            </Field>
                            <Field
                                id={id('extra_guest_centavos')}
                                label="Each extra guest"
                                error={error('extra_guest_centavos')}
                            >
                                <MoneyInput
                                    id={id('extra_guest_centavos')}
                                    required
                                    aria-invalid={error('extra_guest_centavos') ? true : undefined}
                                    centavos={trip.extra_guest_centavos}
                                    onCentavosChange={(extra_guest_centavos) =>
                                        change(trip.key, { extra_guest_centavos })
                                    }
                                />
                            </Field>
                        </div>
                    </fieldset>
                );
            })}
            <FieldError message={errors.trips} />
            <div>
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() =>
                        onChange([
                            ...trips,
                            {
                                tour_package_id: '',
                                price_centavos: null,
                                included_guests: '',
                                extra_guest_centavos: null,
                                key: `trip-${nextKey++}`,
                            },
                        ])
                    }
                >
                    <Plus />
                    Add a trip
                </Button>
            </div>
        </div>
    );
}
