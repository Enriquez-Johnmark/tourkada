import { useForm } from '@inertiajs/react';
import { selectBox } from '@/components/country-fields';
import { Field, FieldError } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import type { Van } from '@/components/ride-form';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { plural, zoneName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Departure } from '@/types';

/** Gives a booked ride another van, such as when one breaks down. */
export function RideVan({ id, van, others }: { id: number; van: string; others: Van[] }) {
    const form = useForm({ vehicle_id: '' });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/ride-van`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => form.reset(),
                });
            }}
        >
            <Section title="Van">
                <p>
                    {van} does this ride. {others.length === 0 && 'No other van is free at this time.'}
                </p>
                {others.length > 0 && (
                    <>
                        <Field
                            id="vehicle_id"
                            label="Use another van"
                            hint="These are free, and have a seat for everyone. The price stays."
                            error={errors.vehicle_id}
                        >
                            <select
                                id="vehicle_id"
                                required
                                className={selectBox}
                                aria-invalid={errors.vehicle_id ? true : undefined}
                                value={form.data.vehicle_id}
                                onChange={(event) => form.setData('vehicle_id', event.target.value)}
                            >
                                <option value="">Choose one</option>
                                {others.map(({ id, name, seats }) => (
                                    <option key={id} value={id}>
                                        {name}, {plural(seats, 'seat')}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <div>
                            <Button type="submit" variant="outline" disabled={form.processing}>
                                Change the van
                            </Button>
                        </div>
                    </>
                )}
            </Section>
        </form>
    );
}

/** Moves a booked ride to another day or time. */
export function RideTime({ departure, today }: { departure: Departure; today: string }) {
    const form = useForm({ day: departure.departs_on, time: departure.departure_time, asked_by_guest: true });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const isSame = data.day === departure.departs_on && data.time === departure.departure_time;

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${departure.id}/ride-time`, { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <Section title="Day and time">
                <Pair>
                    <Field id="day" label="Day" error={errors.day}>
                        <Input
                            id="day"
                            type="date"
                            required
                            min={today}
                            aria-invalid={errors.day ? true : undefined}
                            value={data.day}
                            onChange={(event) => setData('day', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="time"
                        label="Pick-up time"
                        hint={`${zoneName(departure.time_zone)}.`}
                        error={errors.time}
                    >
                        <Input
                            id="time"
                            type="time"
                            required
                            aria-invalid={errors.time ? true : undefined}
                            value={data.time}
                            onChange={(event) => setData('time', event.target.value)}
                        />
                    </Field>
                </Pair>
                <label className="flex min-h-11 max-w-prose items-start gap-3 text-sm">
                    <Checkbox
                        className="mt-0.5"
                        checked={data.asked_by_guest}
                        onCheckedChange={(checked) => setData('asked_by_guest', checked === true)}
                    />
                    <span className="grid gap-0.5">
                        <span className="font-medium">The guest asked for this</span>
                        <span className="text-muted-foreground">
                            If they cancel later, the fee still counts from the day they had first.
                        </span>
                    </span>
                </label>
                <FieldError message={errors.status} />
                <div className="grid gap-2">
                    <Button type="submit" variant="outline" className="w-fit" disabled={form.processing || isSame}>
                        Move the ride
                    </Button>
                    <p className="text-sm text-muted-foreground">
                        The price stays. The guest gets an email with the new time.
                    </p>
                </div>
            </Section>
        </form>
    );
}
