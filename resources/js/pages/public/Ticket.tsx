import { Link } from '@inertiajs/react';
import { CalendarPlus, Printer } from 'lucide-react';
import { SitePage } from '@/components/site-page';
import { tripTimes } from '@/components/tour-dates';
import { pickupText } from '@/components/pickups';
import { RideStops } from '@/components/ride-stops';
import type { Pickup, RideDetails } from '@/types';
import { Button } from '@/components/ui/button';
import type { MyTrip } from '@/pages/public/MyBooking';

interface Props {
    reference: string;
    is_valid: boolean;
    /** The picture that field staff scan. */
    code: string | null;
    guests: (string | null)[];
    pickup: Pickup | null;
    ride: RideDetails | null;
    trip: MyTrip;
    waiver_url: string | null;
    calendar_url: string | null;
}

export default function Ticket({
    reference,
    is_valid,
    code,
    guests,
    pickup,
    ride,
    trip,
    waiver_url,
    calendar_url,
}: Props) {
    if (!is_valid || !code) {
        return (
            <SitePage title="This ticket isn't valid" intro={trip.title}>
                <div className="mx-auto grid max-w-7xl gap-5 px-5 pt-8 text-lg sm:px-8">
                    <p className="max-w-prose">
                        The trip is over, or the booking isn't confirmed any more. Look at your booking to see what
                        changed.
                    </p>
                    <Button asChild className="h-12 w-fit px-6 text-base">
                        <Link href={`/my-booking?reference=${reference}`}>See my booking</Link>
                    </Button>
                </div>
            </SitePage>
        );
    }

    return (
        <SitePage
            title="Your ticket"
            intro={`Show this ${ride ? 'to your driver' : 'when you check in'}, on your phone or on paper.`}
        >
            <div className="mx-auto max-w-7xl px-5 pt-8 sm:px-8">
                {waiver_url && (
                    <div className="mb-6 flex max-w-3xl flex-wrap items-center justify-between gap-4 rounded-3xl bg-(--brand-panel) px-6 py-5 text-lg print:hidden">
                        <p className="max-w-[40ch]">Before the trip, every guest signs our waiver.</p>
                        <Button asChild className="h-12 px-6 text-base">
                            <a href={waiver_url}>Read and sign</a>
                        </Button>
                    </div>
                )}
                <div className="grid max-w-3xl overflow-hidden rounded-3xl border bg-white shadow-float sm:grid-cols-[17rem_minmax(0,1fr)] print:shadow-none">
                    <div className="grid content-center justify-items-center gap-3 bg-(--brand-tint) p-6">
                        <img
                            src={`data:image/svg+xml;utf8,${encodeURIComponent(code)}`}
                            alt={`Code of booking ${reference}`}
                            className="aspect-square w-full max-w-56 rounded-2xl bg-white p-2"
                        />
                        <p className="font-display text-2xl font-bold tracking-[0.12em] tabular-nums">{reference}</p>
                    </div>
                    <div className="grid content-start gap-5 p-6 text-lg">
                        <div>
                            <h2 className="text-2xl font-bold tracking-tight">{trip.title}</h2>
                            <p>{tripTimes(trip, ride ? 'pick-up at' : undefined)}</p>
                        </div>
                        {ride?.pickup_address && <RideStops ride={ride} />}
                        {!ride?.pickup_address && (pickup ?? trip.meeting_point) && (
                            <p>
                                <span className="block font-bold">{pickup ? 'We pick you up at' : 'Meet at'}</span>
                                {pickup ? pickupText(pickup, trip.departs_on) : trip.meeting_point}
                            </p>
                        )}
                        <div>
                            <p className="font-bold">{guests.length === 1 ? 'Guest' : `${guests.length} guests`}</p>
                            <ul>
                                {guests.map((name, index) => (
                                    <li key={index} className="break-words">
                                        {name ?? 'A guest without a name yet'}
                                    </li>
                                ))}
                            </ul>
                        </div>
                        {trip.check_in_info && (
                            <p className="text-base whitespace-pre-line">
                                <span className="block font-bold">Checking in</span>
                                {trip.check_in_info}
                            </p>
                        )}
                    </div>
                </div>
                <div className="flex flex-wrap gap-3 pt-6 print:hidden">
                    {calendar_url && (
                        <Button asChild variant="outline" className="h-12 px-5 text-base">
                            <a href={calendar_url}>
                                <CalendarPlus />
                                Add to my calendar
                            </a>
                        </Button>
                    )}
                    <Button variant="outline" className="h-12 px-5 text-base" onClick={() => window.print()}>
                        <Printer />
                        Print
                    </Button>
                    <Button asChild variant="ghost" className="h-12 px-5 text-base">
                        <Link href={`/my-booking?reference=${reference}`}>See or change my booking</Link>
                    </Button>
                </div>
            </div>
        </SitePage>
    );
}
