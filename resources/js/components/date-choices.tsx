import { FieldError } from '@/components/field';
import { RadioChoice } from '@/components/radio-choice';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatDay, formatTime } from '@/lib/format';
import type { TripDate } from '@/types';

export interface DateAnswer {
    choice: '' | 'accept' | 'other_date' | 'refund';
    departure_id: string;
    /** A free day, for a group that has a boat to itself. */
    day: string;
}

interface Props {
    data: DateAnswer;
    onChange: (changes: Partial<DateAnswer>) => void;
    errors: Record<string, string | undefined>;
    /** The date the company proposed. Nothing when it called the trip off. */
    offer: TripDate | null;
    otherDates: TripDate[];
    /** Radio buttons with one name belong together, so each form on a page needs its own. */
    name: string;
}

/** What a guest can do when the company changes their trip. */
export function DateChoices({ data, onChange, errors, offer, otherDates, name }: Props) {
    const dateId = `${name}-date`;
    const error = errors.departure_id ?? errors.day;

    return (
        <fieldset className="grid gap-1">
            <legend className="sr-only">Answer</legend>
            {offer && (
                <RadioChoice
                    name={name}
                    checked={data.choice === 'accept'}
                    onSelect={() => onChange({ choice: 'accept' })}
                    title={`Move to ${dateText(offer)}`}
                >
                    At no extra cost.
                </RadioChoice>
            )}
            <RadioChoice
                name={name}
                checked={data.choice === 'other_date'}
                disabled={otherDates.length === 0}
                onSelect={() => onChange({ choice: 'other_date' })}
                title="Move to another date"
            >
                {otherDates.length === 0 ? 'No other date has enough seats now.' : 'At no extra cost.'}
            </RadioChoice>
            {data.choice === 'other_date' && (
                <div className="mb-2 ml-7 grid gap-2">
                    <Label htmlFor={dateId}>Date</Label>
                    <Select
                        value={data.departure_id || data.day}
                        onValueChange={(value) => onChange(chosenDate(value))}
                    >
                        <SelectTrigger id={dateId} className="w-full" aria-invalid={error ? true : undefined}>
                            <SelectValue placeholder="Choose a date" />
                        </SelectTrigger>
                        <SelectContent>
                            {otherDates.map((date) => (
                                <SelectItem key={dateValue(date)} value={dateValue(date)}>
                                    {dateText(date)}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                    <FieldError message={error} />
                </div>
            )}
            <RadioChoice
                name={name}
                checked={data.choice === 'refund'}
                onSelect={() => onChange({ choice: 'refund' })}
                title="Cancel with a full refund"
            >
                For everyone on the booking, without a fee.
            </RadioChoice>
            <FieldError message={errors.choice ?? errors.seats} />
        </fieldset>
    );
}

function dateValue({ id, departs_on }: TripDate): string {
    return id === null ? departs_on : String(id);
}

function chosenDate(value: string): Pick<DateAnswer, 'departure_id' | 'day'> {
    return value.includes('-') ? { departure_id: '', day: value } : { departure_id: value, day: '' };
}

export function dateText(date: TripDate): string {
    return `${formatDay(date.departs_on)}, ${formatTime(date.departure_time, date.time_zone)}`;
}
