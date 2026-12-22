import { Link } from '@inertiajs/react';
import { tripTimes } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDateTime, formatPesos, plural } from '@/lib/format';
import type { SeatState } from '@/types';

interface Props {
    reference: string;
    state: SeatState;
    held_until: string | null;
    email: string | null;
    guests: number;
    total_centavos: number;
    tour: { title: string; meeting_point: string | null; check_in_info: string | null };
    date: { departs_on: string; last_day: string; departure_time: string };
}

const headings: Record<SeatState, string> = {
    held: 'We have your booking',
    confirmed: 'Your booking is confirmed',
    expired: 'Your seats are no longer held',
    cancelled: 'This booking is cancelled',
};

export default function Booked({ reference, state, held_until, email, guests, total_centavos, tour, date }: Props) {
    return (
        <SiteLayout
            header={
                <div className="mx-auto grid max-w-6xl gap-8 px-5 pb-14 pt-6 sm:px-8 sm:pt-10">
                    <h1 className="max-w-[16ch] text-[clamp(2.25rem,6.5vw,4.25rem)] font-bold leading-[0.98] tracking-[-0.03em]">
                        {headings[state]}
                    </h1>
                    <div className="grid w-fit gap-1 rounded-lg bg-white px-5 py-4 text-foreground">
                        <p className="text-sm">Booking reference</p>
                        <p className="font-display text-4xl font-bold tracking-[0.06em]">{reference}</p>
                    </div>
                </div>
            }
        >
            <div className="mx-auto grid max-w-6xl gap-14 px-5 pt-14 sm:px-8 md:grid-cols-[3fr_2fr]">
                <section aria-labelledby="next" className="grid content-start gap-5">
                    <h2 id="next" className="text-3xl font-bold tracking-tight">
                        What happens next
                    </h2>
                    {state === 'held' && held_until ? (
                        <ol className="grid list-decimal gap-4 pl-6 text-lg marker:font-display marker:font-bold marker:text-primary">
                            <li className="pl-2">
                                We check your booking. Your seats are held until {formatDateTime(held_until)}.
                            </li>
                            <li className="pl-2">
                                We confirm it by email{email && ` to ${email}`} and tell you how to pay. You haven't
                                paid anything yet.
                            </li>
                            <li className="pl-2">
                                Keep your reference. With it and your last name, you can see your booking at any time.
                            </li>
                        </ol>
                    ) : (
                        <p className="max-w-prose text-lg">
                            {state === 'confirmed'
                                ? 'Everything is set. Come to the meeting point on time.'
                                : 'Choose a date and book again, or contact us.'}
                        </p>
                    )}
                    <div className="flex flex-wrap gap-3 pt-2">
                        <Button asChild className="h-12 px-6 text-base">
                            <Link href={`/my-booking?reference=${reference}`}>See my booking</Link>
                        </Button>
                        <Button asChild variant="outline" className="h-12 px-6 text-base">
                            <Link href="/">See other trips</Link>
                        </Button>
                    </div>
                </section>
                <section aria-labelledby="trip" className="grid content-start gap-3">
                    <h2 id="trip" className="text-2xl font-bold tracking-tight">
                        {tour.title}
                    </h2>
                    <p>{tripTimes(date)}</p>
                    {tour.meeting_point && <p className="font-medium">{tour.meeting_point}</p>}
                    {tour.check_in_info && <p className="whitespace-pre-line">{tour.check_in_info}</p>}
                    <p>
                        {plural(guests, 'guest')}, {formatPesos(total_centavos)} in all
                    </p>
                </section>
            </div>
        </SiteLayout>
    );
}
