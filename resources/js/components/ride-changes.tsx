import { useForm } from '@inertiajs/react';
import { ChangeButtons, ChangeRow } from '@/components/change-list';
import { CheckChoice, ChoiceList, RadioChoice } from '@/components/choice';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import type { Van } from '@/components/ride-form';
import { Input } from '@/components/ui/input';
import { formatDay, formatTime, plural, zoneName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Departure } from '@/types';

interface VanProps {
    id: number;
    van: string;
    /** Free at this time, with a seat for everyone. */
    others: Van[];
    canChange: boolean;
}

/** The van of a booked ride. Another one can take over, such as when it breaks down. */
export function RideVan({ id, van, others, canChange }: VanProps) {
    return (
        <ChangeRow
            title="Van"
            action={canChange && others.length > 0 ? 'Change' : null}
            value={
                <>
                    {van}
                    {canChange && others.length === 0 && (
                        <p className="text-sm font-normal text-muted-foreground">No other van is free at this time.</p>
                    )}
                </>
            }
        >
            {(close) => <VanForm id={id} others={others} onClose={close} />}
        </ChangeRow>
    );
}

function VanForm({ id, others, onClose }: { id: number; others: Van[]; onClose: () => void }) {
    const form = useForm({ vehicle_id: String(others[0].id) });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/ride-van`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <ChoiceList
                title="Which van does it instead?"
                hint="These are free, and have a seat for everyone. The price stays."
                error={errors.vehicle_id ?? errors.status}
            >
                {others.map((other) => (
                    <RadioChoice
                        key={other.id}
                        name="vehicle_id"
                        title={other.name}
                        detail={plural(other.seats, 'seat')}
                        checked={form.data.vehicle_id === String(other.id)}
                        onSelect={() => form.setData('vehicle_id', String(other.id))}
                    />
                ))}
            </ChoiceList>
            <ChangeButtons label="Change the van" processing={form.processing} onCancel={onClose} />
        </form>
    );
}

interface TimeProps {
    departure: Departure;
    today: string;
    canChange: boolean;
}

/** When a booked ride leaves. It can move to another day or time. */
export function RideTime({ departure, today, canChange }: TimeProps) {
    return (
        <ChangeRow
            title="Day and time"
            action={canChange ? 'Change' : null}
            value={
                <>
                    {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                    <span className="font-normal text-muted-foreground">{zoneName(departure.time_zone)}</span>
                </>
            }
        >
            {(close) => <TimeForm departure={departure} today={today} onClose={close} />}
        </ChangeRow>
    );
}

function TimeForm({ departure, today, onClose }: { departure: Departure; today: string; onClose: () => void }) {
    const form = useForm({ day: departure.departs_on, time: departure.departure_time, asked_by_guest: true });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${departure.id}/ride-time`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <Pair>
                <Field id="day" label="New day" error={errors.day}>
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
                    label="New pick-up time"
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
            <CheckChoice
                title="The guest asked for this"
                checked={data.asked_by_guest}
                onChange={(checked) => setData('asked_by_guest', checked)}
            >
                If they cancel later, the fee still counts from the day they had first.
            </CheckChoice>
            <p className="text-sm text-muted-foreground">The price stays. The guest gets an email with the new time.</p>
            <FieldError message={errors.status} />
            <ChangeButtons label="Move the ride" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
