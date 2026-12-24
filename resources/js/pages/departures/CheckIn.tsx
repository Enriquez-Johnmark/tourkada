import { Link, usePage } from '@inertiajs/react';
import { useEffect, useSyncExternalStore } from 'react';
import { CheckInBooking, type ListedBooking } from '@/components/check-in-booking';
import { PickupList, type PickupStops } from '@/components/pickups';
import { RideStops } from '@/components/ride-stops';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos, formatTime, zoneName, plural } from '@/lib/format';
import { keepPage } from '@/lib/kept-pages';
import { useMarks } from '@/lib/marks';
import type { DepartureStatus, Mark, RideDetails, SharedProps } from '@/types';

interface Props {
    trip: {
        id: number;
        title: string;
        status: DepartureStatus;
        departs_on: string;
        departure_time: string;
        time_zone: string;
        meeting_point: string | null;
        check_in_info: string | null;
        briefing_info: string | null;
        vehicles: string[];
    };
    bookings: ListedBooking[];
    /** Who took how much at the meeting point. */
    cash: { name: string; amount_centavos: number }[];
    pickups: PickupStops | null;
    /** Where a van picks its guests up and drops them off. */
    ride: RideDetails | null;
    /** Marks can change now. */
    is_open: boolean;
    is_manager: boolean;
    /** It goes by boat, so the port wants a list. */
    needs_passenger_list: boolean;
    /** Until when this page stays on the phone. */
    kept_until: string | null;
    /** When the server made this page. */
    taken_at: string;
}

export default function CheckIn(props: Props) {
    const { trip, bookings, cash, pickups, ride, is_open, is_manager, needs_passenger_list, kept_until, taken_at } =
        props;
    const userId = usePage<SharedProps>().props.auth?.user.id ?? 0;
    const marks = useMarks(userId);
    const path = `/departures/${trip.id}/check-in`;
    const guests = bookings.flatMap((booking) => booking.guests);
    const count = (mark: Mark | null) => guests.filter((guest) => (marks.of(guest.id) ?? guest).mark === mark).length;
    const isUpcoming = trip.status === 'scheduled' || trip.status === 'confirmed';

    useEffect(() => {
        if (kept_until) {
            void keepPage(path);
        }
    }, [kept_until, path, taken_at]);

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
                    {formatDay(trip.departs_on)}, {formatTime(trip.departure_time)} {zoneName(trip.time_zone)}
                </p>
                {!ride?.pickup_address && trip.meeting_point && <p>Meet at {trip.meeting_point}</p>}
                {trip.vehicles.length > 0 && <p>With {trip.vehicles.join(' and ')}</p>}
                {ride && (
                    <div className="pt-3 text-lg">
                        <RideStops ride={ride} />
                    </div>
                )}
            </div>
            {(trip.check_in_info || trip.briefing_info) && (
                <div className="grid gap-1">
                    <Info title="Check-in information" text={trip.check_in_info} />
                    <Info title="Briefing" text={trip.briefing_info} />
                </div>
            )}
            {(is_open || needs_passenger_list) && (
                <div className="flex flex-wrap gap-3">
                    {is_open && (
                        <>
                            <Button asChild variant="outline" className="h-12 px-5 text-base">
                                <Link href="/ticket-checks">Check a ticket</Link>
                            </Button>
                            <Button asChild variant="outline" className="h-12 px-5 text-base">
                                <Link href={`/departures/${trip.id}/reports`}>Report something</Link>
                            </Button>
                        </>
                    )}
                    {needs_passenger_list && (
                        <Button asChild variant="outline" className="h-12 px-5 text-base">
                            <Link href={`/departures/${trip.id}/passengers`}>Passenger list</Link>
                        </Button>
                    )}
                </div>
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
                    <Signal
                        waiting={marks.waiting}
                        waitingText={marks.waitingText}
                        isStuck={marks.isStuck}
                        isSignedOut={marks.isSignedOut}
                        takenAt={taken_at}
                        keptUntil={kept_until}
                        onSend={marks.send}
                    />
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
                    {cash.length > 0 && (
                        <section className="grid gap-2 border-t pt-6">
                            <h2 className="text-lg font-semibold">Cash taken on this trip</h2>
                            <dl className="grid max-w-md gap-1 tabular-nums">
                                {cash.map(({ name, amount_centavos }) => (
                                    <div key={name} className="flex justify-between gap-4">
                                        <dt>{name}</dt>
                                        <dd className="font-medium">{formatPesos(amount_centavos)}</dd>
                                    </div>
                                ))}
                            </dl>
                            <p className="text-sm">Count it when it is handed over to the office.</p>
                        </section>
                    )}
                </>
            )}
        </PortalLayout>
    );
}

interface SignalProps {
    waiting: number;
    waitingText: string;
    isStuck: boolean;
    isSignedOut: boolean;
    takenAt: string;
    keptUntil: string | null;
    onSend: () => void;
}

/** What a guide has to know about working without a signal. */
function Signal({ waiting, waitingText, isStuck, isSignedOut, takenAt, keptUntil, onSend }: SignalProps) {
    const isOnline = useSyncExternalStore(
        (listener) => {
            window.addEventListener('online', listener);
            window.addEventListener('offline', listener);

            return () => {
                window.removeEventListener('online', listener);
                window.removeEventListener('offline', listener);
            };
        },
        () => navigator.onLine,
        () => true,
    );

    if (waiting > 0 && isSignedOut) {
        return (
            <div role="status" className="grid gap-2 rounded-lg border-2 border-foreground bg-card px-4 py-3">
                <p className="font-semibold">Sign in to send {waitingText}</p>
                <p>They are safe on this phone until then.</p>
                <a href="/login" className="flex min-h-11 w-fit items-center font-medium underline underline-offset-4">
                    Sign in
                </a>
            </div>
        );
    }

    if (!isOnline || (waiting > 0 && isStuck)) {
        return (
            <div role="status" className="grid gap-2 rounded-lg border-2 border-foreground bg-card px-4 py-3">
                <p className="font-semibold">No signal. Keep checking guests in.</p>
                <p>
                    You see the list of {formatDateTime(takenAt)}.{' '}
                    {waiting > 0 &&
                        `${waitingText} ${waiting === 1 ? 'is' : 'are'} on this phone. We send ${waiting === 1 ? 'it' : 'them'} when the signal is back.`}
                </p>
                {waiting > 0 && (
                    <Button variant="outline" className="h-12 w-fit px-5 text-base" onClick={onSend}>
                        Try now
                    </Button>
                )}
            </div>
        );
    }

    return keptUntil ? (
        <p className="text-sm">This list also works without a signal. It leaves this phone when the trip is over.</p>
    ) : null;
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
