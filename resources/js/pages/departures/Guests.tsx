import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { FilterTabs } from '@/components/filter-tabs';
import { PickupList, type PickupStops } from '@/components/pickups';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import {
    countryName,
    formatBirthday,
    formatDateTime,
    formatDay,
    formatTime,
    zoneName,
    plural,
    rateName,
} from '@/lib/format';
import type { Departure, SeatState } from '@/types';

interface ListedGuest {
    id: number;
    name: string | null;
    is_lead: boolean;
    state: SeatState;
    rate_name: string | null;
    extras: string[];
    /** Empty when this trip needs none. */
    waiver: 'signed' | 'missing' | null;
    birthday: string | null;
    nationality: string | null;
    contact_number: string | null;
    whatsapp_number: string | null;
}

interface ListedBooking {
    id: number;
    reference: string;
    emergency_contact_name: string | null;
    emergency_contact_number: string | null;
    guest_request: string | null;
    guests: ListedGuest[];
}

/** Someone who wants to hear about free seats. */
interface Waiting {
    id: number;
    email: string;
    guests: number;
    asked_at: string;
    told_at: string | null;
}

interface Props {
    departure: Departure;
    bookings: ListedBooking[];
    /** How many of each to bring. */
    extras: { name: string; count: number }[];
    pickups: PickupStops | null;
    held: boolean;
    staff: string[];
    /** The names of the vans and boats. */
    vehicles: string[];
    waiting: Waiting[];
}

const choices = [
    { value: 'confirmed', label: 'Confirmed' },
    { value: 'held', label: 'Confirmed and held' },
];

export default function Guests({ departure, bookings, extras, pickups, held, staff, vehicles, waiting }: Props) {
    const path = `/departures/${departure.id}/guests`;
    const query = held ? '?held=true' : '';
    const unsigned = bookings.flatMap((booking) => booking.guests).filter((guest) => guest.waiver === 'missing').length;
    const count = bookings.reduce((sum, booking) => sum + booking.guests.length, 0);

    return (
        <PortalLayout
            title="Guest list"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={`/departures/${departure.id}/edit`}>Back to departure</Link>
                    </Button>
                    {count > 0 && (
                        <>
                            <Button variant="outline" asChild>
                                <Link href={`/departures/${departure.id}/passengers`}>For the port</Link>
                            </Button>
                            <Button variant="outline" asChild>
                                <a href={`${path}/export${query}`} download>
                                    Export
                                </a>
                            </Button>
                            <Button type="button" onClick={() => window.print()}>
                                Print
                            </Button>
                        </>
                    )}
                </>
            }
        >
            <div>
                <p className="font-semibold">{departure.tour_package.title}</p>
                <p className="text-sm text-muted-foreground print:text-foreground">
                    {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                    {zoneName(departure.time_zone)}. {plural(count, 'guest')}, capacity {departure.capacity}.
                    {staff.length > 0 && ` Run by ${staff.join(', ')}.`}
                    {vehicles.length > 0 && ` With ${vehicles.join(' and ')}.`}
                </p>
                {unsigned > 0 && (
                    <p className="mt-2 text-sm">
                        <strong className="font-medium">{plural(unsigned, 'guest')}</strong> still{' '}
                        {unsigned === 1 ? 'has' : 'have'} to sign the waiver. The link is in their emails.
                    </p>
                )}
                {extras.length > 0 && (
                    <p className="mt-2 text-sm">
                        <strong className="font-medium">Extras to bring:</strong>{' '}
                        {extras.map(({ name, count }) => `${name} × ${count}`).join(', ')}
                    </p>
                )}
            </div>
            <div className="print:hidden">
                <FilterTabs
                    label="Guests to show"
                    current={held ? 'held' : 'confirmed'}
                    options={choices}
                    href={(value) => (value === 'held' ? `${path}?held=true` : path)}
                />
            </div>
            {count === 0 ? (
                <p className="text-muted-foreground">
                    {held ? 'Nobody has a seat on this departure yet.' : 'No guests are confirmed yet.'}
                </p>
            ) : (
                <>
                    {pickups && <PickupList pickups={pickups} departsOn={departure.departs_on} />}
                    <table className="w-full border-collapse text-sm max-sm:block print:text-xs">
                        <thead className="max-sm:sr-only">
                            <tr className="border-b text-left">
                                <th scope="col" className="py-2 pr-3 font-medium">
                                    Guest
                                </th>
                                <th scope="col" className="py-2 pr-3 font-medium">
                                    Birthday
                                </th>
                                <th scope="col" className="py-2 pr-3 font-medium">
                                    Nationality
                                </th>
                                <th scope="col" className="py-2 pr-3 font-medium">
                                    Contact
                                </th>
                                <th scope="col" className="py-2 font-medium">
                                    Here
                                </th>
                            </tr>
                        </thead>
                        {bookings.map((booking) => (
                            <tbody key={booking.id} className="border-b max-sm:block">
                                <tr className="max-sm:block">
                                    <th
                                        scope="rowgroup"
                                        colSpan={5}
                                        className="pt-3 pb-1 text-left font-normal text-muted-foreground max-sm:block print:text-foreground"
                                    >
                                        <Link
                                            href={`/bookings/${booking.id}`}
                                            className="font-medium text-foreground tabular-nums underline-offset-4 hover:underline"
                                        >
                                            {booking.reference}
                                        </Link>
                                        {booking.emergency_contact_name || booking.emergency_contact_number ? (
                                            <>
                                                {'. In an emergency: '}
                                                {[booking.emergency_contact_name, booking.emergency_contact_number]
                                                    .filter(Boolean)
                                                    .join(', ')}
                                            </>
                                        ) : (
                                            '. No emergency contact yet'
                                        )}
                                        {booking.guest_request && (
                                            <span className="block max-w-prose break-words whitespace-pre-wrap text-foreground">
                                                <strong className="font-medium">They ask:</strong>{' '}
                                                {booking.guest_request}
                                            </span>
                                        )}
                                    </th>
                                </tr>
                                {booking.guests.map((guest) => (
                                    <GuestRow key={guest.id} guest={guest} />
                                ))}
                            </tbody>
                        ))}
                    </table>
                    <p className="text-sm text-muted-foreground print:hidden">
                        The export also has addresses and emails, and is recorded in the audit log. Keep it safe, and
                        delete it when you no longer need it.
                    </p>
                </>
            )}
            {waiting.length > 0 && <WaitingList waiting={waiting} />}
        </PortalLayout>
    );
}

function WaitingList({ waiting }: { waiting: Waiting[] }) {
    return (
        <section aria-labelledby="waiting" className="grid gap-3 border-t pt-6 print:hidden">
            <h2 id="waiting" className="font-semibold">
                Waiting list
            </h2>
            <p className="max-w-prose text-sm text-muted-foreground">
                They get one email when enough seats are free, in this order. Waiting holds no seat.
            </p>
            <ol className="divide-y rounded-lg border bg-card">
                {waiting.map(({ id, email, guests, asked_at, told_at }) => (
                    <li key={id} className="flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3">
                        <div className="min-w-0 flex-1">
                            <p className="font-medium break-words">
                                {email}, {plural(guests, 'guest')}
                            </p>
                            <p className="text-sm text-muted-foreground">
                                {told_at
                                    ? `Told about free seats ${formatDateTime(told_at)}`
                                    : `Asked ${formatDateTime(asked_at)}`}
                            </p>
                        </div>
                        <ConfirmButton
                            label="Remove"
                            title="Take them off the waiting list?"
                            description={`${email} won't hear about free seats on this date.`}
                            href={`/waiting-list-entries/${id}`}
                            method="delete"
                        />
                    </li>
                ))}
            </ol>
        </section>
    );
}

function GuestRow({ guest }: { guest: ListedGuest }) {
    const numbers = [guest.contact_number, guest.whatsapp_number && `WhatsApp ${guest.whatsapp_number}`];
    const notes = [
        guest.is_lead && 'Lead guest',
        guest.rate_name && rateName(guest.rate_name),
        ...guest.extras,
        guest.state === 'held' && 'Held, not confirmed',
        guest.waiver === 'signed' && 'Waiver signed',
    ].filter(Boolean);

    return (
        <tr className="break-inside-avoid align-top max-sm:grid max-sm:grid-cols-[1fr_auto] max-sm:gap-x-3 max-sm:pb-3">
            <td className="py-2 pr-3 max-sm:pb-0">
                <span className="font-medium">{guest.name ?? 'No name yet'}</span>
                {notes.length > 0 && (
                    <span className="block text-xs text-muted-foreground print:text-foreground">
                        {notes.join(', ')}
                    </span>
                )}
                {guest.waiver === 'missing' && (
                    <span className="block text-xs font-medium text-destructive print:text-foreground">
                        Waiver not signed
                    </span>
                )}
            </td>
            <td className="py-2 pr-3 max-sm:order-1 max-sm:pb-0">{guest.birthday && formatBirthday(guest.birthday)}</td>
            <td className="py-2 pr-3 max-sm:order-2 max-sm:col-span-2 max-sm:py-0">
                {guest.nationality && countryName(guest.nationality)}
            </td>
            <td className="py-2 pr-3 tabular-nums max-sm:order-3 max-sm:col-span-2 max-sm:py-0">
                {numbers.filter(Boolean).map((number, index) => (
                    <Fragment key={number}>
                        {index > 0 && <br />}
                        {number}
                    </Fragment>
                ))}
            </td>
            <td className="py-2 max-sm:hidden print:table-cell">
                <span aria-hidden className="block size-4 rounded-xs border border-foreground" />
            </td>
        </tr>
    );
}
