import { Link, useForm } from '@inertiajs/react';
import { CountInput } from '@/components/count-input';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { OverCapacityReason, SeatFields, type SeatData } from '@/components/seat-fields';
import { SeatsLeft } from '@/components/seats-left';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatPesos, formatTime, plural, rateName, sourceNames } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { BookingSource, Departure, Rate, Taken } from '@/types';

interface Props {
    departure: Departure;
    rates: Rate[];
    seats: Taken;
    is_open: boolean;
    can_hold: boolean;
}

interface FormData extends SeatData {
    source: BookingSource | '';
    seats: { rate_name: string | null; count: number }[];
    first_name: string;
    last_name: string;
    email: string;
    contact_number: string;
}

/** Bookings from the site and from agents are not made here. */
const sources: BookingSource[] = ['walk_in', 'phone', 'social_media', 'email'];

export default function New({ departure, rates, seats, is_open, can_hold }: Props) {
    const form = useForm<FormData>({
        source: '',
        seats: rates.map((rate, index) => ({ rate_name: rate.name, count: index === 0 ? 1 : 0 })),
        first_name: '',
        last_name: '',
        email: '',
        contact_number: '',
        status: can_hold ? 'held' : 'confirmed',
        hold_until: '',
        over_capacity_reason: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const guests = data.seats.reduce((sum, choice) => sum + choice.count, 0);
    const total = data.seats.reduce((sum, choice, index) => sum + choice.count * rates[index].price_centavos, 0);
    const isTooMany = guests > departure.capacity - seats.confirmed - seats.held;

    const text = (name: 'first_name' | 'last_name' | 'email' | 'contact_number') => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <PortalLayout
            title="New booking"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/bookings/create">Choose another departure</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3">
                <p>
                    <Link
                        href={`/departures/${departure.id}/edit`}
                        className="font-semibold underline-offset-4 hover:underline"
                    >
                        {departure.tour_package.title}
                    </Link>
                    <span className="block text-sm text-muted-foreground">
                        {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)} Philippine time
                    </span>
                </p>
                <SeatsLeft seats={seats} capacity={departure.capacity} />
            </div>
            {!is_open ? (
                <p>This departure takes no bookings. It isn't on sale, or it has already left.</p>
            ) : (
                <form
                    className="grid gap-10"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/departures/${departure.id}/bookings`, {
                            preserveScroll: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Section title="Guests">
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
                                        value={data.seats[index].count}
                                        invalid={errors.seats !== undefined}
                                        onChange={(count) =>
                                            setData(
                                                'seats',
                                                data.seats.map((choice, position) =>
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
                        <FieldError message={errors.seats} />
                        {(isTooMany || errors.seats) && guests > 0 && (
                            <OverCapacityReason
                                value={data.over_capacity_reason}
                                onChange={(reason) => setData('over_capacity_reason', reason)}
                                error={errors.over_capacity_reason}
                            />
                        )}
                    </Section>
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
                        <p className="text-sm text-muted-foreground">
                            Add the other guests' names and details after you save.
                        </p>
                    </Section>
                    <Section title="Booking">
                        <Field id="source" label="Where it came from" error={errors.source}>
                            <Select
                                value={data.source}
                                onValueChange={(source) => setData('source', source as BookingSource)}
                            >
                                <SelectTrigger
                                    id="source"
                                    className="w-full sm:max-w-64"
                                    aria-invalid={errors.source ? true : undefined}
                                >
                                    <SelectValue placeholder="Choose one" />
                                </SelectTrigger>
                                <SelectContent>
                                    {sources.map((source) => (
                                        <SelectItem key={source} value={source}>
                                            {sourceNames[source]}
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </Field>
                        <SeatFields
                            data={data}
                            onChange={(changes) => setData({ ...data, ...changes })}
                            errors={errors}
                            canHold={can_hold}
                        />
                    </Section>
                    <SaveBar
                        label={data.status === 'held' ? 'Hold seats' : 'Confirm booking'}
                        processing={form.processing}
                        error={errors.status ?? (form.hasErrors ? 'Check the marked fields.' : null)}
                    />
                </form>
            )}
        </PortalLayout>
    );
}
