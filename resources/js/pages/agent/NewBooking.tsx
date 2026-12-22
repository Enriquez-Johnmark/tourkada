import { Link, useForm } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { emptyGuests, GuestCounts, LeadGuest, type NewGuests } from '@/components/new-booking-fields';
import { leftText } from '@/components/seats-left';
import { TripCard } from '@/components/trip-card';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Rate, Trip } from '@/types';

interface Props {
    departure: Trip;
    rates: Rate[];
    seats_left: number;
    is_open: boolean;
}

export default function NewBooking({ departure, rates, seats_left, is_open }: Props) {
    const form = useForm<NewGuests>(emptyGuests(rates));
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <PortalLayout
            title="New booking"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/agent/bookings/create">Choose another departure</Link>
                </Button>
            }
        >
            <TripCard trip={departure}>
                <strong className="font-semibold tabular-nums">{leftText(Math.max(seats_left, 0))}</strong>
            </TripCard>
            {!is_open || seats_left <= 0 ? (
                <p>
                    {is_open
                        ? 'This departure is full. Choose another one, or ask the company.'
                        : 'Booking has closed for this departure. Ask the company if they can still take your customer.'}
                </p>
            ) : (
                <form
                    className="grid gap-10"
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
                    <p className="max-w-prose text-sm text-muted-foreground">
                        The seats are held for 24 hours at most. If the company doesn't confirm the booking in that
                        time, they are freed.
                    </p>
                    <SaveBar
                        label="Hold seats"
                        processing={form.processing}
                        error={
                            errors.status ?? errors.hold_until ?? (form.hasErrors ? 'Check the marked fields.' : null)
                        }
                    />
                </form>
            )}
        </PortalLayout>
    );
}
