import { Link, router } from '@inertiajs/react';
import { Check, Phone, X } from 'lucide-react';
import { useState } from 'react';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, plural, telLink } from '@/lib/format';
import type { DepartureStatus, Mark } from '@/types';

interface ListedGuest {
    id: number;
    name: string | null;
    is_lead: boolean;
    contact_number: string | null;
    whatsapp_number: string | null;
    mark: Mark | null;
    no_show_override_reason: string | null;
}

interface ListedBooking {
    reference: string;
    emergency_contact_name: string | null;
    emergency_contact_number: string | null;
    guest_request: string | null;
    guests: ListedGuest[];
}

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
    };
    bookings: ListedBooking[];
    /** Marks can change now. */
    is_open: boolean;
    is_manager: boolean;
}

export default function CheckIn({ trip, bookings, is_open, is_manager }: Props) {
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
            </div>
            {(trip.check_in_info || trip.briefing_info) && (
                <div className="grid gap-1">
                    <Info title="Check-in information" text={trip.check_in_info} />
                    <Info title="Briefing" text={trip.briefing_info} />
                </div>
            )}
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
                            <li key={booking.reference} className="grid gap-2">
                                <h2 className="text-sm font-semibold tabular-nums">Booking {booking.reference}</h2>
                                {booking.guest_request && (
                                    <p className="max-w-prose break-words whitespace-pre-wrap">
                                        <strong className="font-semibold">They ask:</strong> {booking.guest_request}
                                    </p>
                                )}
                                <ul className="divide-y rounded-lg border bg-card">
                                    {booking.guests.map((guest) => (
                                        <GuestRow
                                            key={guest.id}
                                            guest={guest}
                                            isOpen={is_open}
                                            canOverride={is_manager}
                                        />
                                    ))}
                                </ul>
                                <EmergencyContact booking={booking} />
                            </li>
                        ))}
                    </ul>
                </>
            )}
        </PortalLayout>
    );
}

function GuestRow({ guest, isOpen, canOverride }: { guest: ListedGuest; isOpen: boolean; canOverride: boolean }) {
    const [saving, setSaving] = useState<Mark | 'none' | null>(null);
    const [problem, setProblem] = useState<string | null>(null);
    const name = guest.name ?? 'No name yet';
    const choose = (chosen: Mark) => {
        const mark = guest.mark === chosen ? null : chosen;

        setSaving(mark ?? 'none');
        setProblem(null);
        router.put(
            `/guests/${guest.id}/check-in`,
            { mark },
            {
                preserveScroll: true,
                preserveState: true,
                onError: (errors) => setProblem(errors.mark ?? 'Not saved. Try again.'),
                onNetworkError: () => {
                    setProblem('Not saved. Check your signal and try again.');

                    return false;
                },
                onFinish: () => setSaving(null),
            },
        );
    };

    return (
        <li className="grid gap-3 px-4 py-4">
            <div>
                <p className="text-lg font-semibold">{name}</p>
                {guest.is_lead && <p className="text-sm">Lead guest</p>}
                {guest.no_show_override_reason && (
                    <p className="text-sm">No-show overridden. Reason: {guest.no_show_override_reason}</p>
                )}
            </div>
            {(guest.contact_number || guest.whatsapp_number) && (
                <div className="flex flex-wrap gap-x-6">
                    {guest.contact_number && <CallLink number={guest.contact_number} who={name} />}
                    {guest.whatsapp_number && guest.whatsapp_number !== guest.contact_number && (
                        <CallLink number={guest.whatsapp_number} who={name} label="WhatsApp" />
                    )}
                </div>
            )}
            {isOpen ? (
                <div className="grid grid-cols-2 gap-3 sm:max-w-md">
                    <Button
                        type="button"
                        variant={guest.mark === 'arrived' ? 'default' : 'outline'}
                        className="h-12 text-base"
                        aria-pressed={guest.mark === 'arrived'}
                        aria-label={`Arrived: ${name}`}
                        disabled={saving !== null}
                        onClick={() => choose('arrived')}
                    >
                        {guest.mark === 'arrived' && <Check aria-hidden />}
                        Arrived
                    </Button>
                    <Button
                        type="button"
                        variant={guest.mark === 'no_show' ? 'secondary' : 'outline'}
                        className="h-12 text-base aria-pressed:border-foreground aria-pressed:border-2"
                        aria-pressed={guest.mark === 'no_show'}
                        aria-label={`No-show: ${name}`}
                        disabled={saving !== null}
                        onClick={() => choose('no_show')}
                    >
                        {guest.mark === 'no_show' && <X aria-hidden />}
                        No-show
                    </Button>
                </div>
            ) : (
                guest.mark && <p className="font-medium">{guest.mark === 'arrived' ? 'Arrived' : 'No-show'}</p>
            )}
            {problem && (
                <p role="alert" className="font-medium text-destructive">
                    {problem}
                </p>
            )}
            {canOverride && guest.mark === 'no_show' && (
                <div>
                    <ReasonButton
                        label="Override no-show"
                        name={name}
                        title={`Override the no-show of ${name}?`}
                        description="Being a no-show then costs this guest nothing."
                        hint="Such as an illness or a cancelled flight."
                        keep="Keep no-show"
                        href={`/guests/${guest.id}/no-show-override`}
                    />
                </div>
            )}
        </li>
    );
}

function EmergencyContact({ booking }: { booking: ListedBooking }) {
    const { emergency_contact_name: name, emergency_contact_number: number } = booking;

    if (!name && !number) {
        return <p className="text-sm">No emergency contact yet.</p>;
    }

    return (
        <div className="flex flex-wrap items-center gap-x-4 text-sm">
            <span>In an emergency: {name ?? 'no name'}</span>
            {number && <CallLink number={number} who={name ?? 'the emergency contact'} />}
        </div>
    );
}

function CallLink({ number, who, label }: { number: string; who: string; label?: string }) {
    return (
        <a
            href={telLink(number)}
            aria-label={`Call ${who}, ${number}`}
            className="flex min-h-11 items-center gap-2 font-medium tabular-nums underline underline-offset-4"
        >
            <Phone aria-hidden className="size-4" />
            {label && `${label} `}
            {number}
        </a>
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
