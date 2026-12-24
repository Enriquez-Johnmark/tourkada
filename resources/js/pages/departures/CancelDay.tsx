import { Link, router, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { formatDay, formatTime, plural } from '@/lib/format';

interface Trip {
    id: number;
    title: string;
    departure_time: string;
    time_zone: string;
    guests: number;
    has_left: boolean;
}

interface Props {
    day: string;
    today: string;
    trips: Trip[];
}

export default function CancelDay({ day, today, trips }: Props) {
    return (
        <PortalLayout
            title="Cancel a day"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/departures/calendar">Calendar</Link>
                </Button>
            }
        >
            <p className="max-w-prose text-muted-foreground">
                For bad weather, or when the port closes. It cancels all the trips you choose in one step.
            </p>
            <Field id="day" label="Day">
                <Input
                    id="day"
                    type="date"
                    className="max-w-52"
                    min={today}
                    value={day}
                    onChange={(event) => {
                        if (event.target.value) {
                            router.get('/cancelled-days/create', { day: event.target.value }, { preserveState: true });
                        }
                    }}
                />
            </Field>
            {trips.length === 0 ? (
                <p>No trips leave on {formatDay(day)}.</p>
            ) : (
                <CancelForm key={`${day} ${trips.map((trip) => trip.id).join()}`} day={day} trips={trips} />
            )}
        </PortalLayout>
    );
}

function CancelForm({ day, trips }: { day: string; trips: Trip[] }) {
    const form = useForm({
        day,
        reason: '',
        departure_ids: trips.filter((trip) => !trip.has_left).map((trip) => trip.id),
    });
    const { data, setData, errors } = form;
    const chosen = trips.filter((trip) => data.departure_ids.includes(trip.id));
    const guests = chosen.reduce((sum, trip) => sum + trip.guests, 0);
    const problem = errors.departure_ids ?? (errors as Record<string, string>).status;

    return (
        <form
            className="grid gap-6"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/cancelled-days', { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <Section title="Trips that won't run">
                <ul className="grid divide-y rounded-lg border bg-card">
                    {trips.map((trip) => (
                        <li key={trip.id}>
                            <label className="flex min-h-11 items-start gap-3 px-4 py-3">
                                <input
                                    type="checkbox"
                                    className="mt-1 size-4 shrink-0 accent-primary"
                                    checked={data.departure_ids.includes(trip.id)}
                                    onChange={(event) =>
                                        setData(
                                            'departure_ids',
                                            event.target.checked
                                                ? [...data.departure_ids, trip.id]
                                                : data.departure_ids.filter((id) => id !== trip.id),
                                        )
                                    }
                                />
                                <span>
                                    <span className="block font-medium">{trip.title}</span>
                                    <span className="text-sm text-muted-foreground">
                                        {formatTime(trip.departure_time, trip.time_zone)},{' '}
                                        {plural(trip.guests, 'guest')}
                                        {trip.has_left && ', already left'}
                                    </span>
                                </span>
                            </label>
                        </li>
                    ))}
                </ul>
                <FieldError message={problem} />
            </Section>
            <Section title="What guests read">
                <Field
                    id="reason"
                    label="Reason"
                    hint="Such as: the Coast Guard closed the port because of strong winds."
                    error={errors.reason}
                >
                    <Textarea
                        id="reason"
                        maxLength={500}
                        rows={3}
                        required
                        aria-invalid={errors.reason ? true : undefined}
                        value={data.reason}
                        onChange={(event) => setData('reason', event.target.value)}
                    />
                </Field>
                <p className="max-w-prose text-sm">
                    Each booking gets one email. The guests choose another date at no extra cost, or all their money
                    back. They have at least 3 days to choose.
                </p>
            </Section>
            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" variant="destructive" disabled={form.processing || chosen.length === 0}>
                    {chosen.length === 0 ? 'Cancel trips' : `Cancel ${plural(chosen.length, 'trip')}`}
                </Button>
                <p className="text-sm text-muted-foreground">
                    {guests > 0 ? `${plural(guests, 'guest')} on ${formatDay(day)}. ` : ''}It can't be undone.
                </p>
            </div>
        </form>
    );
}
