import { useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';

interface Props {
    /** The departure. */
    id: number;
    boat: string;
    today: string;
    departsOn: string;
}

/** Moves the trip of a group that has a boat to itself. */
export function BoatDay({ id, boat, today, departsOn }: Props) {
    const form = useForm({ day: '', asked_by_group: true });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/boat-day`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => form.reset(),
                });
            }}
        >
            <Section title="Move to another day">
                <p className="max-w-prose text-sm text-muted-foreground">
                    The group keeps {boat}, their price and what they paid, and gets an email with the new day.
                </p>
                <Field id="day" label="New day" error={errors.day}>
                    <Input
                        id="day"
                        type="date"
                        required
                        min={today}
                        className="sm:max-w-64"
                        aria-invalid={errors.day ? true : undefined}
                        value={data.day}
                        onChange={(event) => setData('day', event.target.value)}
                    />
                </Field>
                <label className="flex min-h-11 max-w-prose items-start gap-3 text-sm">
                    <Checkbox
                        className="mt-0.5"
                        checked={data.asked_by_group}
                        onCheckedChange={(checked) => setData('asked_by_group', checked === true)}
                    />
                    <span className="grid gap-0.5">
                        <span className="font-medium">The group asked for this</span>
                        <span className="text-muted-foreground">
                            If they cancel later, the fee still counts from the day they had first.
                        </span>
                    </span>
                </label>
                <FieldError message={errors.status} />
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing || data.day === departsOn}>
                        Move the trip
                    </Button>
                </div>
            </Section>
        </form>
    );
}
