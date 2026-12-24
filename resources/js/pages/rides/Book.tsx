import { Link, useForm } from '@inertiajs/react';
import { CountInput } from '@/components/count-input';
import { selectBox } from '@/components/country-fields';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { RideDetailsFields } from '@/components/ride-details';
import { SeatFields } from '@/components/seat-fields';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatPesos, sourceNames, zoneName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { BookingSource } from '@/types';

interface Choice {
    id: number;
    title: string;
    price_centavos: number;
    time_zone: string;
    /** It goes to a place, instead of staying with the guests. */
    has_end: boolean;
    most: number;
}

/** Bookings from the site and from agents are not made here. */
const sources: BookingSource[] = ['walk_in', 'phone', 'social_media', 'email'];

export default function Book({ rides, today }: { rides: Choice[]; today: string }) {
    const form = useForm({
        ride_id: rides.length === 1 ? String(rides[0].id) : '',
        day: '',
        time: '',
        guests: 2,
        source: 'phone' as BookingSource,
        first_name: '',
        last_name: '',
        email: '',
        contact_number: '',
        pickup_address: '',
        dropoff_address: '',
        flight_number: '',
        status: 'held' as 'held' | 'confirmed',
        hold_until: '',
        over_capacity_reason: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const ride = rides.find(({ id }) => String(id) === data.ride_id);
    const text = (name: 'day' | 'time' | 'first_name' | 'last_name' | 'email' | 'contact_number') => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <PortalLayout
            title="Book a van"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/rides">Back to private vans</Link>
                </Button>
            }
        >
            {rides.length === 0 ? (
                <p>
                    <Link href="/rides" className="underline underline-offset-4">
                        Add a ride with a van
                    </Link>{' '}
                    first.
                </p>
            ) : (
                <form
                    className="grid gap-10"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/ride-bookings', { preserveScroll: true, onError: focusFirstError });
                    }}
                >
                    <Section title="The ride">
                        <Field id="ride_id" label="Ride" error={errors.ride_id ?? errors.status}>
                            <select
                                id="ride_id"
                                required
                                className={selectBox}
                                aria-invalid={errors.ride_id ? true : undefined}
                                value={data.ride_id}
                                onChange={(event) => setData('ride_id', event.target.value)}
                            >
                                <option value="">Choose one</option>
                                {rides.map(({ id, title, price_centavos }) => (
                                    <option key={id} value={id}>
                                        {title}, {formatPesos(price_centavos)}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Pair>
                            <Field id="day" label="Day" error={errors.day}>
                                <Input {...text('day')} type="date" required min={today} />
                            </Field>
                            <Field
                                id="time"
                                label="Pick-up time"
                                hint={ride ? `${zoneName(ride.time_zone)}. Any time that a van is free.` : undefined}
                                error={errors.time}
                            >
                                <Input {...text('time')} type="time" required />
                            </Field>
                        </Pair>
                        <div className="grid gap-2">
                            <div className="flex flex-wrap items-center justify-between gap-3 sm:max-w-80">
                                <Label htmlFor="guests" className="grid gap-0.5">
                                    Guests
                                    {ride && (
                                        <span className="font-normal text-muted-foreground">At most {ride.most}</span>
                                    )}
                                </Label>
                                <CountInput
                                    id="guests"
                                    name="guests"
                                    value={data.guests}
                                    invalid={errors.guests !== undefined}
                                    onChange={(guests) => setData('guests', guests)}
                                />
                            </div>
                            <FieldError message={errors.guests} />
                        </div>
                    </Section>
                    <Section title="Who and where">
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
                            <Field
                                id="contact_number"
                                label="Contact number"
                                hint="With the country code. The driver calls this number."
                                error={errors.contact_number}
                            >
                                <Input {...text('contact_number')} type="tel" maxLength={40} />
                            </Field>
                            <Field id="email" label="Email" hint="For the booking and the ticket." error={errors.email}>
                                <Input {...text('email')} type="email" maxLength={255} />
                            </Field>
                        </Pair>
                        <RideDetailsFields
                            data={data}
                            onChange={(changes) => setData({ ...data, ...changes })}
                            errors={errors}
                            byHours={ride?.has_end === false}
                            isOffice
                        />
                    </Section>
                    <Section title="Booking">
                        <Field id="source" label="Where it came from" error={errors.source}>
                            <select
                                id="source"
                                className={selectBox}
                                value={data.source}
                                onChange={(event) => setData('source', event.target.value as BookingSource)}
                            >
                                {sources.map((source) => (
                                    <option key={source} value={source}>
                                        {sourceNames[source]}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <SeatFields
                            data={data}
                            onChange={(changes) => setData({ ...data, ...changes })}
                            errors={errors}
                            canHold
                        />
                    </Section>
                    <SaveBar
                        label="Save booking"
                        processing={form.processing}
                        error={form.hasErrors ? 'Check the marked fields.' : null}
                    />
                </form>
            )}
        </PortalLayout>
    );
}
