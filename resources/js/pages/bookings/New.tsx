import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { BoatGuests, emptyGuests, GuestCounts, LeadGuest, type NewGuests } from '@/components/new-booking-fields';
import { OverCapacityReason, SeatFields, type SeatData } from '@/components/seat-fields';
import { SeatsLeft } from '@/components/seats-left';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, zoneName, sourceNames } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { BookingSource, Departure, Rate, ReturningCustomer, Taken } from '@/types';

interface Props {
    departure: Departure;
    rates: Rate[];
    seats: Taken;
    /** How many guests the price of a whole boat covers. Nothing for a shared trip. */
    included_guests: number | null;
    is_open: boolean;
    can_hold: boolean;
    customer: ReturningCustomer | null;
}

interface FormData extends SeatData, NewGuests {
    source: BookingSource | '';
    affiliate_code: string;
    /** Whose other details the lead guest starts with. */
    customer_id: number | null;
}

/** Bookings from the site and from agents are not made here. */
const sources: BookingSource[] = ['walk_in', 'phone', 'social_media', 'email'];

export default function New({ departure, rates, seats, included_guests, is_open, can_hold, customer }: Props) {
    const form = useForm<FormData>({
        source: '',
        affiliate_code: '',
        ...emptyGuests(rates),
        ...(customer && {
            first_name: customer.first_name ?? '',
            last_name: customer.last_name,
            email: customer.email ?? '',
            contact_number: customer.contact_number ?? '',
        }),
        customer_id: customer?.id ?? null,
        status: can_hold ? 'held' : 'confirmed',
        hold_until: '',
        over_capacity_reason: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const guests = data.seats.reduce((sum, choice) => sum + choice.count, 0);
    const isTooMany = guests > departure.capacity - seats.confirmed - seats.held;

    return (
        <PortalLayout
            isForm
            title="New booking"
            back={{ href: '/bookings', label: 'bookings' }}
            actions={
                <Button variant="outline" asChild>
                    <Link href={`/bookings/create${customer ? `?customer=${customer.id}` : ''}`}>
                        Choose another departure
                    </Link>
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
                        {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                        {zoneName(departure.time_zone)}
                    </span>
                </p>
                <SeatsLeft seats={seats} departure={departure} />
            </div>
            {!is_open ? (
                <p>This departure takes no bookings. It isn't on sale, or it has already left.</p>
            ) : (
                <form
                    className="grid gap-5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/departures/${departure.id}/bookings`, {
                            preserveScroll: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Section title="Guests">
                        {included_guests === null ? (
                            <GuestCounts
                                rates={rates}
                                seats={data.seats}
                                onChange={(seats) => setData('seats', seats)}
                                isInvalid={errors.seats !== undefined}
                            />
                        ) : (
                            <BoatGuests
                                rates={rates}
                                included={included_guests}
                                count={guests}
                                onChange={(count) => setData('seats', [{ rate_name: rates[0].name, count }])}
                                isInvalid={errors.seats !== undefined}
                            />
                        )}
                        <FieldError message={errors.seats} />
                        {(isTooMany || errors.seats) && guests > 0 && (
                            <OverCapacityReason
                                value={data.over_capacity_reason}
                                onChange={(reason) => setData('over_capacity_reason', reason)}
                                error={errors.over_capacity_reason}
                            />
                        )}
                    </Section>
                    {customer && (
                        <p className="max-w-prose">
                            {customer.name} booked before. Their birthday, nationality, address and WhatsApp number come
                            along from the last time.
                        </p>
                    )}
                    <LeadGuest data={data} onChange={(changes) => setData({ ...data, ...changes })} errors={errors} />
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
                        <Field
                            id="affiliate_code"
                            label="Code (optional)"
                            hint="Of an agent who sent the guest, or a promo code. Its discount comes off the prices above."
                            error={errors.affiliate_code}
                        >
                            <Input
                                id="affiliate_code"
                                maxLength={20}
                                autoCapitalize="characters"
                                autoComplete="off"
                                className="uppercase sm:max-w-64"
                                aria-invalid={errors.affiliate_code ? true : undefined}
                                value={data.affiliate_code}
                                onChange={(event) => setData('affiliate_code', event.target.value)}
                            />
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
                        isDirty={form.isDirty}
                        error={errors.status ?? (form.hasErrors ? 'Check the marked fields.' : null)}
                    />
                </form>
            )}
        </PortalLayout>
    );
}
