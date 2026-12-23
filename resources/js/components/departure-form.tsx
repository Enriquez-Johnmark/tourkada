import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { type PackageChoice, PackageSelect } from '@/components/package-select';
import { MoneyInput } from '@/components/money-input';
import { Input } from '@/components/ui/input';
import { daysBefore, formatPesos } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Departure } from '@/types';

interface FormData {
    tour_package_id: string;
    departs_on: string;
    departure_time: string;
    min_pax: string;
    capacity: string;
    decision_on: string;
    own_price_centavos: number | null;
}

interface Props {
    packages: PackageChoice[];
    today: string;
    departure?: Departure;
}

export function DepartureForm({ packages, today, departure }: Props) {
    const form = useForm<FormData>({
        tour_package_id: String(departure?.tour_package_id ?? ''),
        departs_on: departure?.departs_on ?? '',
        departure_time: departure?.departure_time ?? '',
        min_pax: String(departure?.min_pax ?? ''),
        capacity: String(departure?.capacity ?? ''),
        decision_on: departure?.decision_on ?? '',
        own_price_centavos: departure?.own_price_centavos ?? null,
    });
    const [decisionEdited, setDecisionEdited] = useState(departure !== undefined);
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const isFixed = departure !== undefined && departure.status !== 'draft';

    const text = (name: Exclude<keyof FormData, 'own_price_centavos'>) => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    // The package decides how many days before the trip. Close to the date, the decision is due today...
    const decisionDate = (tour: PackageChoice | undefined, departsOn: string) => {
        if (decisionEdited || !tour || !departsOn) {
            return data.decision_on;
        }

        const planned = daysBefore(departsOn, tour.decision_days);

        return planned < today && departsOn >= today ? today : planned;
    };
    const chosen = packages.find((tour) => String(tour.id) === data.tour_package_id);

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                const options = { preserveScroll: true, onError: focusFirstError };

                if (departure) {
                    form.put(`/departures/${departure.id}`, options);
                } else {
                    form.post('/departures', options);
                }
            }}
        >
            {isFixed ? (
                <p className="max-w-prose text-sm text-muted-foreground">
                    The package, date and time are fixed once a departure is scheduled. To run it on another date, move
                    its guests to another departure.
                </p>
            ) : (
                <Section title="Trip">
                    <PackageSelect
                        packages={packages}
                        value={data.tour_package_id}
                        error={errors.tour_package_id}
                        onChange={(tour) =>
                            setData({
                                ...data,
                                tour_package_id: String(tour.id),
                                departure_time: tour.departure_time ?? data.departure_time,
                                min_pax: String(tour.min_pax),
                                capacity: String(tour.max_pax),
                                decision_on: decisionDate(tour, data.departs_on),
                            })
                        }
                    />
                    <Pair>
                        <Field id="departs_on" label="Date" error={errors.departs_on}>
                            <Input
                                {...text('departs_on')}
                                type="date"
                                min={today}
                                required
                                onChange={(event) => {
                                    const departs_on = event.target.value;
                                    setData({ ...data, departs_on, decision_on: decisionDate(chosen, departs_on) });
                                }}
                            />
                        </Field>
                        <Field
                            id="departure_time"
                            label="Departure time"
                            hint="Philippine time."
                            error={errors.departure_time}
                        >
                            <Input {...text('departure_time')} type="time" required />
                        </Field>
                    </Pair>
                </Section>
            )}

            <Section title="Guests">
                <Pair>
                    <Field
                        id="min_pax"
                        label="Minimum guests"
                        hint="Below this, you decide whether the trip runs."
                        error={errors.min_pax}
                    >
                        <Input {...text('min_pax')} type="number" min={1} max={1000} required />
                    </Field>
                    <Field
                        id="capacity"
                        label="Capacity"
                        hint="The most guests this departure can take."
                        error={errors.capacity}
                    >
                        <Input {...text('capacity')} type="number" min={1} max={1000} required />
                    </Field>
                    <Field
                        id="decision_on"
                        label="Decision date"
                        hint="The day you decide on a trip that hasn't reached its minimum."
                        error={errors.decision_on}
                    >
                        <Input
                            {...text('decision_on')}
                            type="date"
                            max={data.departs_on || undefined}
                            required
                            onChange={(event) => {
                                setDecisionEdited(true);
                                setData('decision_on', event.target.value);
                            }}
                        />
                    </Field>
                </Pair>
            </Section>

            <Section title="Price">
                <div className="max-w-sm">
                    <Field
                        id="own_price_centavos"
                        label="Price per guest on this date (optional)"
                        hint={`Leave it empty to use the package's price${
                            chosen ? `, ${formatPesos(chosen.base_price_centavos)} now` : ''
                        }. Its other prices, such as for children, go up or down by as much. Bookings you have already keep theirs.`}
                        error={errors.own_price_centavos}
                    >
                        <MoneyInput
                            id="own_price_centavos"
                            aria-invalid={errors.own_price_centavos ? true : undefined}
                            centavos={data.own_price_centavos}
                            onCentavosChange={(amount) => setData('own_price_centavos', amount)}
                        />
                    </Field>
                </div>
            </Section>

            <SaveBar
                label={departure ? 'Save changes' : 'Save as draft'}
                processing={form.processing}
                error={form.hasErrors ? (errors.status ?? 'Not saved. Please fix the fields marked in red.') : null}
            />
        </form>
    );
}
