import { useForm } from '@inertiajs/react';
import { ChangeButtons } from '@/components/change-list';
import { CheckChoice } from '@/components/choice';
import { Field, FieldError } from '@/components/field';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';

interface Props {
    /** The departure. */
    id: number;
    boat: string;
    today: string;
    onClose: () => void;
}

/** Moves the trip of a group that has a boat to itself. */
export function BoatDay({ id, boat, today, onClose }: Props) {
    const form = useForm({ day: '', asked_by_group: true });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/boat-day`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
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
            <CheckChoice
                title="The group asked for this"
                checked={data.asked_by_group}
                onChange={(checked) => setData('asked_by_group', checked)}
            >
                If they cancel later, the fee still counts from the day they had first.
            </CheckChoice>
            <FieldError message={errors.status} />
            <ChangeButtons label="Move the trip" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
