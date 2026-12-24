import { useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { tripTimes } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { formatPesos, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { MyTrip } from '@/pages/public/MyBooking';

interface Choice {
    id: number;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
    seats_left: number;
    total_centavos: number;
}

interface Props {
    reference: string;
    trip: MyTrip;
    total_centavos: number;
    /** What cancelling costs today. */
    fee_centavos: number;
    choices: Choice[];
}

export default function MyMove({ reference, trip, total_centavos, fee_centavos, choices }: Props) {
    const form = useForm<{ departure_id: number | null; note: string }>({ departure_id: null, note: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <SitePage
            title="Ask for another date"
            intro={`${trip.title}, now on ${tripTimes(trip)}`}
            back={{ href: '/my-booking', label: `Back to booking ${reference}` }}
        >
            <form
                className="mx-auto grid max-w-7xl gap-8 px-5 pt-12 sm:px-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/my-booking/move', { preserveScroll: 'errors', onError: focusFirstError });
                }}
            >
                {choices.length === 0 ? (
                    <p className="max-w-prose text-lg">
                        No other date has enough seats for you now.{' '}
                        <a href="#contact" className="font-medium text-primary underline underline-offset-4">
                            Contact us
                        </a>
                        , and we look for one together.
                    </p>
                ) : (
                    <div className="grid max-w-3xl gap-8">
                        <fieldset className="grid gap-2">
                            <legend className="contents">
                                <span className="mb-2 font-display text-2xl font-bold tracking-tight">
                                    Which date suits you?
                                </span>
                            </legend>
                            <div className="divide-y border-y">
                                {choices.map((choice, index) => (
                                    <label
                                        key={choice.id}
                                        className="flex min-h-14 cursor-pointer items-start gap-4 px-2 py-3 has-checked:bg-(--brand-tint)"
                                    >
                                        <input
                                            type="radio"
                                            name="departure_id"
                                            id={index === 0 ? 'departure_id' : undefined}
                                            required
                                            className="mt-1 size-5 shrink-0 accent-primary"
                                            checked={data.departure_id === choice.id}
                                            onChange={() => setData('departure_id', choice.id)}
                                        />
                                        <span className="grid min-w-0 flex-1 gap-x-6 sm:grid-cols-[1fr_auto]">
                                            <span className="font-medium">{tripTimes(choice)}</span>
                                            <span className="tabular-nums sm:text-right">
                                                {priceText(choice.total_centavos, total_centavos)}
                                            </span>
                                            <span className="text-sm">{plural(choice.seats_left, 'seat')} left</span>
                                        </span>
                                    </label>
                                ))}
                            </div>
                            <FieldError message={errors.departure_id} />
                        </fieldset>
                        <Field id="note" label="Anything we should know? (optional)" error={errors.note}>
                            <Textarea
                                id="note"
                                className="text-base"
                                rows={3}
                                maxLength={500}
                                value={data.note}
                                onChange={(event) => setData('note', event.target.value)}
                            />
                        </Field>
                        <div className="grid max-w-prose gap-2">
                            <p>
                                Your seats stay on the old date until we say yes. We hold no seats on the new date
                                before that, so it can fill up.
                            </p>
                            <p>
                                We charge no fee for moving.{' '}
                                {fee_centavos > 0
                                    ? `Cancelling costs ${formatPesos(fee_centavos)} today, and moving to a later date doesn't make it cheaper.`
                                    : "If you cancel later, moving doesn't make it cheaper. We count the days left before your old trip today, or before your new trip on the day you cancel, whichever is fewer."}
                            </p>
                        </div>
                        <div className="grid gap-3">
                            <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                                Send request
                            </Button>
                            <FieldError message={errors.status} />
                        </div>
                    </div>
                )}
            </form>
        </SitePage>
    );
}

function priceText(there: number, now: number): string {
    if (there === now) {
        return `${formatPesos(there)}, the same`;
    }

    return `${formatPesos(there)}, ${formatPesos(Math.abs(there - now))} ${there > now ? 'more' : 'less'}`;
}
