import { Field } from '@/components/field';
import { Textarea } from '@/components/ui/textarea';

interface Props {
    value: string;
    onChange: (text: string) => void;
    error?: string;
    /** The booking site has larger controls. */
    className?: string;
}

/** What the guests want the company to know. The person at the meeting point reads it too. */
export function GuestRequest({ value, onChange, error, className }: Props) {
    return (
        <Field
            id="guest_request"
            label="Requests (optional)"
            hint="Such as food, health, a birthday or the hotel. The guide reads this too."
            error={error}
        >
            <Textarea
                id="guest_request"
                maxLength={1000}
                className={className}
                aria-invalid={error ? true : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
            />
        </Field>
    );
}
