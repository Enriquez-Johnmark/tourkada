import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { emptyGuests, GuestCounts, LeadGuest, type NewGuests } from '@/components/new-booking-fields';
import { leftText } from '@/components/seats-left';
import { TripCard } from '@/components/trip-card';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDiscount } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Discount, Rate, Trip } from '@/types';

interface Props {
    departure: Trip;
    rates: Rate[];
    seats_left: number;
    is_open: boolean;
    /** While booking has not opened yet. */
    opens_on: string | null;
    /** The agent's own codes, with what they give today. */
    codes: { code: string; discount: Discount | null }[];
}

export default function NewBooking({ departure, rates, seats_left, is_open, opens_on, codes }: Props) {
    const form = useForm<NewGuests & { affiliate_code: string }>({ ...emptyGuests(rates), affiliate_code: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <PortalLayout
            isForm
            title="New booking"
            back={{ href: '/agent/bookings', label: 'bookings' }}
            actions={
                <Button variant="outline" asChild>
                    <Link href="/agent/bookings/create">Choose another departure</Link>
                </Button>
            }
        >
            <TripCard trip={departure}>
                <strong className="font-semibold tabular-nums">{leftText(Math.max(seats_left, 0))}</strong>
            </TripCard>
            {opens_on ? (
                <p>Booking for this departure opens on {formatDay(opens_on)}.</p>
            ) : !is_open || seats_left <= 0 ? (
                <p>
                    {is_open
                        ? 'This departure is full. Choose another one, or ask the company.'
                        : 'Booking has closed for this departure. Ask the company if they can still take your customer.'}
                </p>
            ) : (
                <form
                    className="grid gap-5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/agent/departures/${departure.id}/bookings`, {
                            preserveScroll: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Section title="Guests">
                        <GuestCounts
                            rates={rates}
                            seats={data.seats}
                            onChange={(seats) => setData('seats', seats)}
                            isInvalid={errors.seats !== undefined}
                        />
                        <FieldError message={errors.seats} />
                    </Section>
                    <LeadGuest data={data} onChange={(changes) => setData({ ...data, ...changes })} errors={errors} />
                    {codes.length > 0 && (
                        <Section title="Discount">
                            <Field id="affiliate_code" label="Your code (optional)" error={errors.affiliate_code}>
                                <Select
                                    value={data.affiliate_code || 'none'}
                                    onValueChange={(code) => setData('affiliate_code', code === 'none' ? '' : code)}
                                >
                                    <SelectTrigger id="affiliate_code" className="w-full sm:max-w-64">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="none">No code</SelectItem>
                                        {codes.map(({ code, discount }) => (
                                            <SelectItem key={code} value={code}>
                                                {code}, {discount ? formatDiscount(discount) : 'no discount'}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                            </Field>
                        </Section>
                    )}
                    <p className="max-w-prose text-sm text-muted-foreground">
                        The seats are held for 24 hours at most. If the company doesn't confirm the booking in that
                        time, they are freed.
                    </p>
                    <SaveBar
                        label="Hold seats"
                        processing={form.processing}
                        isDirty={form.isDirty}
                        error={
                            errors.status ?? errors.hold_until ?? (form.hasErrors ? 'Check the marked fields.' : null)
                        }
                    />
                </form>
            )}
        </PortalLayout>
    );
}
