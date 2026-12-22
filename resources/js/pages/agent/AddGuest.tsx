import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { RateSelect } from '@/components/rate-select';
import { TripCard } from '@/components/trip-card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Booking, Rate, Trip } from '@/types';

interface Props {
    booking: Pick<Booking, 'id' | 'reference'>;
    rates: Rate[];
    departure: Trip;
}

export default function AddGuest({ booking, rates, departure }: Props) {
    const form = useForm<{ first_name: string; last_name: string; rate_name: string | null }>({
        first_name: '',
        last_name: '',
        rate_name: null,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <PortalLayout
            title="Add a guest"
            actions={
                <Button variant="outline" asChild>
                    <Link href={`/agent/bookings/${booking.id}`}>Back to {booking.reference}</Link>
                </Button>
            }
        >
            <TripCard trip={departure} />
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(`/agent/bookings/${booking.id}/guests`, {
                        preserveScroll: true,
                        onError: focusFirstError,
                    });
                }}
            >
                <Section title="Guest">
                    <Pair>
                        <Field
                            id="last_name"
                            label="Last name (optional)"
                            hint="You can add it later. A guest with only one name has it here."
                            error={errors.last_name}
                        >
                            <Input
                                id="last_name"
                                maxLength={100}
                                aria-invalid={errors.last_name ? true : undefined}
                                value={data.last_name}
                                onChange={(event) => setData('last_name', event.target.value)}
                            />
                        </Field>
                        <Field id="first_name" label="First name (optional)" error={errors.first_name}>
                            <Input
                                id="first_name"
                                maxLength={100}
                                aria-invalid={errors.first_name ? true : undefined}
                                value={data.first_name}
                                onChange={(event) => setData('first_name', event.target.value)}
                            />
                        </Field>
                    </Pair>
                    <RateSelect
                        rates={rates}
                        value={data.rate_name}
                        onChange={(name) => setData('rate_name', name)}
                        error={errors.rate_name}
                    />
                    <FieldError message={errors.seats} />
                    <p className="text-sm text-muted-foreground">
                        The seat is held until the company confirms it, for 24 hours at most.
                    </p>
                </Section>
                <SaveBar
                    label="Add guest"
                    processing={form.processing}
                    error={errors.status ?? errors.hold_until ?? (form.hasErrors ? 'Check the marked fields.' : null)}
                />
            </form>
        </PortalLayout>
    );
}
