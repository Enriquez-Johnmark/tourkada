import type { ReactNode } from 'react';
import { Field, FieldError } from '@/components/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';

export interface SeatData {
    status: 'held' | 'confirmed';
    hold_until: string;
    over_capacity_reason: string;
}

interface Props {
    data: SeatData;
    onChange: (changes: Partial<SeatData>) => void;
    errors: Record<string, string | undefined>;
    /** The booking cutoff has passed, so only confirmed seats are possible. */
    canHold: boolean;
}

/** Hold or confirm the seats of a new booking or guest. */
export function SeatFields({ data, onChange, errors, canHold }: Props) {
    return (
        <>
            <fieldset className="grid gap-1">
                <legend className="mb-1 text-sm font-medium">Seats</legend>
                <Choice
                    checked={data.status === 'held'}
                    disabled={!canHold}
                    onSelect={() => onChange({ status: 'held' })}
                    title="Hold"
                >
                    {canHold
                        ? 'Keep the seats for a while. They are freed if nobody confirms in time.'
                        : 'The booking cutoff has passed, so seats can only be confirmed.'}
                </Choice>
                <Choice
                    checked={data.status === 'confirmed'}
                    onSelect={() => onChange({ status: 'confirmed', hold_until: '' })}
                    title="Confirm"
                >
                    The guests are coming for certain.
                </Choice>
            </fieldset>
            {data.status === 'held' && (
                <HoldUntil
                    value={data.hold_until}
                    onChange={(hold_until) => onChange({ hold_until })}
                    error={errors.hold_until}
                    hint="Philippine time. Leave it empty to hold them for 24 hours."
                />
            )}
            {data.status === 'confirmed' && <FieldError message={errors.hold_until} />}
        </>
    );
}

interface HoldUntilProps {
    value: string;
    onChange: (value: string) => void;
    error?: string;
    hint: string;
    required?: boolean;
}

export function HoldUntil({ value, onChange, error, hint, required }: HoldUntilProps) {
    return (
        <Field id="hold_until" label={required ? 'Hold until' : 'Hold until (optional)'} hint={hint} error={error}>
            <Input
                id="hold_until"
                type="datetime-local"
                className="sm:max-w-64"
                required={required}
                aria-invalid={error ? true : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
            />
        </Field>
    );
}

interface OverCapacityProps {
    value: string;
    onChange: (value: string) => void;
    error?: string;
}

/** Shown when the seats don't fit. The server asks for the reason, so it is never skipped. */
export function OverCapacityReason({ value, onChange, error }: OverCapacityProps) {
    return (
        <Field
            id="over_capacity_reason"
            label="Reason to go over capacity"
            hint="Such as a bigger van. It is kept in the booking's history."
            error={error}
        >
            <Textarea
                id="over_capacity_reason"
                rows={2}
                maxLength={500}
                required
                aria-invalid={error ? true : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
            />
        </Field>
    );
}

interface ChoiceProps {
    checked: boolean;
    disabled?: boolean;
    onSelect: () => void;
    title: string;
    children: ReactNode;
}

function Choice({ checked, disabled, onSelect, title, children }: ChoiceProps) {
    return (
        <label className="flex min-h-11 items-start gap-3 py-2 text-sm has-disabled:text-muted-foreground">
            <input
                type="radio"
                name="status"
                className="mt-0.5 size-4 shrink-0 accent-primary"
                checked={checked}
                disabled={disabled}
                onChange={onSelect}
            />
            <span>
                <span className="block font-medium">{title}</span>
                <span className="text-muted-foreground">{children}</span>
            </span>
        </label>
    );
}
