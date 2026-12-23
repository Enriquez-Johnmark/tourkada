import { Link, useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { seatsText, tripTimes } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { SaleDate } from '@/types';

interface Props {
    tour: { slug: string; title: string };
    date: SaleDate;
    max_guests: number;
}

/** Where a guest asks to hear about free seats on a full date. */
export default function WaitingList({ tour, date, max_guests }: Props) {
    const form = useForm({ email: '', guests: 2, website: '' });
    const { data, setData, errors } = form;
    const isOpen = date.availability === 'open';
    const canAsk = isOpen || date.availability === 'full';
    const back = { href: `/tours/${tour.slug}`, label: tour.title };

    if (form.wasSuccessful) {
        return (
            <SitePage title="We'll write to you" back={back}>
                <div role="status" className="mx-auto grid max-w-7xl gap-5 px-5 pt-8 text-lg sm:px-8">
                    <p className="max-w-prose">
                        You're on the waiting list for {tripTimes(date)}. When seats are free, we email you in the order
                        people asked. Book as soon as you read it, because we can't hold the seats.
                    </p>
                    <Button asChild variant="outline" className="h-12 w-fit px-6 text-base">
                        <Link href={`/tours/${tour.slug}#dates`}>See other dates</Link>
                    </Button>
                </div>
            </SitePage>
        );
    }

    return (
        <SitePage
            title={canAsk ? 'Tell me when seats are free' : 'Nobody can book this date'}
            intro={`${tour.title}, ${tripTimes(date)}`}
            back={back}
        >
            <div className="mx-auto grid max-w-7xl gap-8 px-5 pt-8 sm:px-8">
                {isOpen && (
                    <div className="grid max-w-xl gap-4 rounded-3xl bg-(--brand-panel) p-6 text-lg">
                        <p>{plural(date.seats_left, 'seat is', 'seats are')} free now. Enough for you? Then book.</p>
                        <Button asChild className="h-12 w-fit px-6 text-base">
                            <Link href={`/book/${date.id}`}>Book this date</Link>
                        </Button>
                    </div>
                )}
                {canAsk ? (
                    <form
                        className="grid max-w-xl gap-6"
                        onSubmit={(event) => {
                            event.preventDefault();
                            form.post(`/waiting-list/${date.id}`, { preserveState: true, onError: focusFirstError });
                        }}
                    >
                        <Field id="guests" label="How many of you?" error={errors.guests}>
                            <Input
                                id="guests"
                                type="number"
                                className="h-12 max-w-32 text-base"
                                required
                                min={1}
                                max={max_guests}
                                aria-invalid={errors.guests ? true : undefined}
                                value={data.guests}
                                onChange={(event) => setData('guests', Number(event.target.value))}
                            />
                        </Field>
                        <Field
                            id="email"
                            label="Email address"
                            hint="We write once, only about this date, and forget your address after the trip."
                            error={errors.email}
                        >
                            <Input
                                id="email"
                                type="email"
                                className="h-12 text-base"
                                required
                                maxLength={255}
                                autoComplete="email"
                                aria-invalid={errors.email ? true : undefined}
                                value={data.email}
                                onChange={(event) => setData('email', event.target.value)}
                            />
                        </Field>
                        <div hidden>
                            <label htmlFor="website">Leave this empty</label>
                            <input
                                id="website"
                                tabIndex={-1}
                                autoComplete="off"
                                value={data.website}
                                onChange={(event) => setData('website', event.target.value)}
                            />
                        </div>
                        <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                            {form.processing ? 'Sending…' : 'Tell me'}
                        </Button>
                    </form>
                ) : (
                    <div className="grid gap-5 text-lg">
                        <p>{seatsText(date.availability, 0)}.</p>
                        <Button asChild className="h-12 w-fit px-6 text-base">
                            <Link href={`/tours/${tour.slug}#dates`}>See other dates</Link>
                        </Button>
                    </div>
                )}
            </div>
        </SitePage>
    );
}
