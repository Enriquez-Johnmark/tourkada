import { useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Terms } from '@/components/terms';
import { tripTimes } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { formatPesos, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { MovedFees, type MyTrip } from '@/pages/public/MyBooking';
import type { Terms as TermsShape } from '@/types';

interface Props {
    reference: string;
    trip: MyTrip;
    days_left: number;
    days_left_when_moved: number | null;
    guests: { id: number; name: string; is_confirmed: boolean; fee_centavos: number }[];
    terms: TermsShape;
}

export default function MyCancellation({ reference, trip, days_left, days_left_when_moved, guests, terms }: Props) {
    const form = useForm({
        // A van comes for everyone or not at all...
        guest_ids: trip.is_ride ? guests.map(({ id }) => id) : ([] as number[]),
        reason: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const leaving = guests.filter((guest) => data.guest_ids.includes(guest.id));
    const fee = leaving.reduce((sum, guest) => sum + guest.fee_centavos, 0);
    const isEveryone = leaving.length === guests.length;
    // Nobody at the office has to look at a booking that was never confirmed...
    const isDirect = isEveryone && guests.every((guest) => !guest.is_confirmed);

    return (
        <SitePage
            title={trip.is_ride ? 'Cancel your ride' : 'Cancel'}
            intro={`${trip.title}, ${tripTimes(trip)}`}
            back={{ href: '/my-booking', label: `Back to booking ${reference}` }}
        >
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16">
                <form
                    className="grid min-w-0 content-start gap-8"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/my-booking/cancellation', { preserveScroll: 'errors', onError: focusFirstError });
                    }}
                >
                    {!trip.is_ride && (
                        <fieldset className="grid gap-2">
                            <legend className="contents">
                                <span className="mb-2 font-display text-2xl font-bold tracking-tight">
                                    Who isn't coming?
                                </span>
                            </legend>
                            <div className="divide-y border-y">
                                {guests.length > 1 && (
                                    <label className="flex min-h-12 cursor-pointer items-center gap-4 px-2 py-3 font-medium">
                                        <input
                                            type="checkbox"
                                            className="size-5 shrink-0 accent-primary"
                                            checked={isEveryone}
                                            onChange={(event) =>
                                                setData(
                                                    'guest_ids',
                                                    event.target.checked ? guests.map(({ id }) => id) : [],
                                                )
                                            }
                                        />
                                        Everyone
                                    </label>
                                )}
                                {guests.map((guest, index) => (
                                    <label
                                        key={guest.id}
                                        className="flex min-h-12 cursor-pointer items-center gap-4 px-2 py-3 has-checked:bg-(--brand-tint)"
                                    >
                                        <input
                                            type="checkbox"
                                            id={index === 0 ? 'guest_ids' : undefined}
                                            className="size-5 shrink-0 accent-primary"
                                            checked={data.guest_ids.includes(guest.id)}
                                            onChange={(event) =>
                                                setData(
                                                    'guest_ids',
                                                    event.target.checked
                                                        ? [...data.guest_ids, guest.id]
                                                        : data.guest_ids.filter((id) => id !== guest.id),
                                                )
                                            }
                                        />
                                        <span className="min-w-0 flex-1 break-words">{guest.name}</span>
                                        <span className="tabular-nums">
                                            {guest.fee_centavos === 0
                                                ? 'No fee'
                                                : `Fee ${formatPesos(guest.fee_centavos)}`}
                                        </span>
                                    </label>
                                ))}
                            </div>
                            <FieldError message={errors.guest_ids} />
                        </fieldset>
                    )}
                    <Field id="reason" label="Reason" error={errors.reason}>
                        <Textarea
                            id="reason"
                            className="text-base"
                            rows={3}
                            required
                            maxLength={500}
                            aria-invalid={errors.reason ? true : undefined}
                            value={data.reason}
                            onChange={(event) => setData('reason', event.target.value)}
                        />
                    </Field>
                    <div className="grid gap-3">
                        <p aria-live="polite" className="text-lg font-medium">
                            {leaving.length === 0
                                ? "Choose who isn't coming to see the fee."
                                : `${trip.is_ride ? 'The whole ride' : plural(leaving.length, 'guest')}, cancellation fee ${formatPesos(fee)}`}
                        </p>
                        <p className="max-w-prose">
                            {isDirect
                                ? "We haven't confirmed your booking yet, so this cancels it at once. It can't be undone."
                                : 'We cancel after we read your request, and email you when it is done. The fee counts from today, however long that takes.'}
                        </p>
                        <Button
                            type="submit"
                            variant="destructive"
                            className="h-12 w-fit px-6 text-base"
                            disabled={form.processing || leaving.length === 0}
                        >
                            {isDirect ? 'Cancel my booking' : 'Ask to cancel'}
                        </Button>
                        <FieldError message={errors.status} />
                    </div>
                </form>
                <section aria-labelledby="fees" className="grid content-start gap-4">
                    <h2 id="fees" className="text-2xl font-bold tracking-tight">
                        How we count the fee
                    </h2>
                    <p>
                        {days_left === 0
                            ? `Your ${trip.is_ride ? 'ride' : 'trip'} is today.`
                            : `Your ${trip.is_ride ? 'ride' : 'trip'} is in ${plural(days_left, 'day')}.`}
                    </p>
                    {days_left_when_moved !== null && <MovedFees days={days_left_when_moved} />}
                    <Terms terms={terms} />
                </section>
            </div>
        </SitePage>
    );
}
