import { Link } from '@inertiajs/react';
import { IslandChart } from '@/components/island-chart';
import { tripTimes } from '@/components/tour-dates';
import { pickupText } from '@/components/pickups';
import { RideStops } from '@/components/ride-stops';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDateTime, formatPesos, formatPrice, plural } from '@/lib/format';
import type { Money, SeatState, Pickup, RideDetails } from '@/types';

interface Props {
    reference: string;
    state: SeatState;
    held_until: string | null;
    email: string | null;
    guests: number;
    total_centavos: number;
    pickup: Pickup | null;
    /** Where the van picks them up and drops them off. Nothing for any other trip. */
    ride: RideDetails | null;
    /** The ride in the other direction, while guests can book it. */
    way_back: { title: string; price_centavos: number; url: string } | null;
    /** Where to see how to pay, when the company says so. */
    pay_url: string | null;
    pays_online: boolean;
    money: Money;
    tour: { title: string; meeting_point: string | null; check_in_info: string | null };
    date: { departs_on: string; last_day: string; departure_time: string; time_zone: string };
}

const headings: Record<SeatState, string> = {
    held: 'We have your booking',
    confirmed: 'Your booking is confirmed',
    expired: 'Your seats are no longer held',
    cancelled: 'This booking is cancelled',
};

export default function Booked({
    reference,
    state,
    held_until,
    email,
    guests,
    total_centavos,
    pickup,
    ride,
    way_back,
    pay_url,
    pays_online,
    money,
    tour,
    date,
}: Props) {
    const places = ride ? 'van' : 'seats';

    return (
        <SiteLayout>
            <div className="px-3 sm:px-4">
                <div className="relative isolate overflow-hidden rounded-4xl bg-primary text-primary-foreground">
                    <IslandChart
                        seed={tour.title}
                        isOutline
                        className="absolute inset-y-0 right-0 -z-10 hidden w-3/5 md:block"
                    />
                    <div className="mx-auto grid max-w-7xl gap-10 p-6 pt-24 sm:p-8 sm:pt-28 lg:pt-32 lg:pb-12">
                        <h1 className="max-w-[14ch] text-[clamp(2.5rem,7vw,5.5rem)] font-bold leading-[0.96] tracking-[-0.04em]">
                            {ride && state === 'expired' ? 'Your van is no longer held' : headings[state]}
                        </h1>
                        <div className="grid w-fit gap-1 rounded-2xl bg-white px-6 py-4 text-foreground">
                            <p className="text-sm font-medium">Booking reference</p>
                            <p className="font-display text-4xl font-bold tracking-[0.06em]">{reference}</p>
                        </div>
                    </div>
                </div>
            </div>
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-14 sm:px-8 md:grid-cols-[3fr_2fr]">
                <section aria-labelledby="next" className="grid content-start gap-5">
                    <h2 id="next" className="text-3xl font-bold tracking-tight">
                        What happens next
                    </h2>
                    {state === 'held' && held_until && pay_url ? (
                        <ol className="grid list-decimal gap-4 pl-6 text-lg marker:font-display marker:font-bold marker:text-primary">
                            <li className="pl-2">
                                Pay {formatPesos(money.due_now_centavos)} by {formatDateTime(held_until)}. That keeps
                                your {places}.
                            </li>
                            {!pays_online && <li className="pl-2">Show us the receipt on the same page.</li>}
                            <li className="pl-2">
                                {pays_online ? 'We confirm' : 'We check it and confirm'} your booking by email
                                {email && ` to ${email}`}.
                            </li>
                        </ol>
                    ) : state === 'held' && held_until ? (
                        <ol className="grid list-decimal gap-4 pl-6 text-lg marker:font-display marker:font-bold marker:text-primary">
                            <li className="pl-2">
                                We check your booking. We hold your {places} until {formatDateTime(held_until)}.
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
                                ? ride
                                    ? 'Everything is set. The van comes to your pick-up on time.'
                                    : 'Everything is set. Come to the meeting point on time.'
                                : 'Choose a date and book again, or contact us.'}
                        </p>
                    )}
                    <div className="flex flex-wrap gap-3 pt-2">
                        {pay_url && (
                            <Button asChild className="h-12 px-6 text-base">
                                <a href={pay_url}>{pays_online ? 'Pay now' : 'See how to pay'}</a>
                            </Button>
                        )}
                        <Button asChild variant={pay_url ? 'outline' : 'default'} className="h-12 px-6 text-base">
                            <Link href={`/my-booking?reference=${reference}`}>See my booking</Link>
                        </Button>
                        {!pay_url && (
                            <Button asChild variant="outline" className="h-12 px-6 text-base">
                                <Link href="/">See other trips</Link>
                            </Button>
                        )}
                    </div>
                    {way_back && (state === 'held' || state === 'confirmed') && (
                        <div className="mt-4 flex flex-wrap items-center justify-between gap-4 rounded-3xl bg-(--brand-tint) px-6 py-5">
                            <div>
                                <h3 className="text-xl font-bold tracking-tight">Need a ride back?</h3>
                                <p>
                                    {way_back.title}, {formatPrice(way_back.price_centavos)}. We fill in your details.
                                </p>
                            </div>
                            <Button asChild variant="outline" className="h-12 bg-white px-6 text-base">
                                <Link href={way_back.url}>Book the way back</Link>
                            </Button>
                        </div>
                    )}
                </section>
                <section
                    aria-labelledby="trip"
                    className="grid content-start gap-3 self-start rounded-3xl bg-(--brand-panel) p-6"
                >
                    <h2 id="trip" className="text-2xl font-bold tracking-tight">
                        {tour.title}
                    </h2>
                    <p>{tripTimes(date, ride ? 'pick-up at' : undefined)}</p>
                    {ride ? (
                        <RideStops ride={ride} />
                    ) : pickup ? (
                        <p className="font-medium">Pick-up: {pickupText(pickup, date.departs_on)}</p>
                    ) : (
                        tour.meeting_point && <p className="font-medium">{tour.meeting_point}</p>
                    )}
                    {tour.check_in_info && <p className="whitespace-pre-line">{tour.check_in_info}</p>}
                    <p>
                        {plural(guests, 'guest')}, {formatPesos(total_centavos)} in all
                    </p>
                </section>
            </div>
        </SiteLayout>
    );
}
