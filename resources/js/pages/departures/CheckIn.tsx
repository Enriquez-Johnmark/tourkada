import { Link } from '@inertiajs/react';
import { CheckInBooking, type ListedBooking } from '@/components/check-in-booking';
import { PickupList, type PickupStops } from '@/components/pickups';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, plural } from '@/lib/format';
import type { DepartureStatus, Mark } from '@/types';

interface Props {
    trip: {
        id: number;
        title: string;
        status: DepartureStatus;
        departs_on: string;
        departure_time: string;
        meeting_point: string | null;
        check_in_info: string | null;
        briefing_info: string | null;
        vehicles: string[];
    };
    bookings: ListedBooking[];
    pickups: PickupStops | null;
    /** Marks can change now. */
    is_open: boolean;
    is_manager: boolean;
}

export default function CheckIn({ trip, bookings, pickups, is_open, is_manager }: Props) {
    const guests = bookings.flatMap((booking) => booking.guests);
    const count = (mark: Mark | null) => guests.filter((guest) => guest.mark === mark).length;
    const isUpcoming = trip.status === 'scheduled' || trip.status === 'confirmed';

    return (
        <PortalLayout
            title="Check in"
            actions={
                <Button variant="outline" asChild>
                    <Link href={is_manager ? `/departures/${trip.id}/edit` : '/portal'}>
                        {is_manager ? 'Back to departure' : 'All departures'}
                    </Link>
                </Button>
            }
        >
            <div>
                <p className="text-lg font-semibold">{trip.title}</p>
                <p>
                    {formatDay(trip.departs_on)}, {formatTime(trip.departure_time)} Philippine time
                </p>
                {trip.meeting_point && <p>Meet at {trip.meeting_point}</p>}
                {trip.vehicles.length > 0 && <p>With {trip.vehicles.join(' and ')}</p>}
            </div>
            {(trip.check_in_info || trip.briefing_info) && (
                <div className="grid gap-1">
                    <Info title="Check-in information" text={trip.check_in_info} />
                    <Info title="Briefing" text={trip.briefing_info} />
                </div>
            )}
            {is_open && (
                <Button asChild variant="outline" className="h-12 w-fit px-5 text-base">
                    <Link href="/ticket-checks">Check a ticket</Link>
                </Button>
            )}
            {pickups && <PickupList pickups={pickups} departsOn={trip.departs_on} />}
            {!is_open && isUpcoming && (
                <p className="rounded-md border bg-card px-3 py-2">
                    You can check guests in on {formatDay(trip.departs_on)}.
                </p>
            )}
            {guests.length === 0 ? (
                <p>No guests are confirmed yet.</p>
            ) : (
                <>
                    <p
                        role="status"
                        className="sticky top-0 z-10 -mx-4 border-y bg-card px-4 py-3 font-semibold tabular-nums md:mx-0 md:rounded-lg md:border"
                    >
                        {count('arrived')} of {plural(guests.length, 'guest')} arrived
                        <span className="block font-normal">
                            {count(null)} not marked, {plural(count('no_show'), 'no-show')}
                        </span>
                    </p>
                    <ul className="grid gap-6">
                        {bookings.map((booking) => (
                            <CheckInBooking
                                key={booking.reference}
                                booking={booking}
                                isOpen={is_open}
                                canOverride={is_manager}
                            />
                        ))}
                    </ul>
                </>
            )}
        </PortalLayout>
    );
}

function Info({ title, text }: { title: string; text: string | null }) {
    return text ? (
        <details>
            <summary className="flex min-h-11 w-fit cursor-pointer items-center font-medium underline underline-offset-4">
                {title}
            </summary>
            <p className="pb-2 break-words whitespace-pre-wrap">{text}</p>
        </details>
    ) : null;
}
