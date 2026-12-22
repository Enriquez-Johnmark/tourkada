import { Link, router } from '@inertiajs/react';
import { BookingStatusBadge } from '@/components/booking-status';
import { ReasonButton } from '@/components/reason-button';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { countryName, formatDateTime, formatPesos, rateName, telLink } from '@/lib/format';
import type { Guest, SeatState } from '@/types';

export type BookingGuest = Guest & { state: SeatState };

interface Props {
    bookingId: number;
    guests: BookingGuest[];
    /** The departure has run or was called off, so nobody can cancel any more. */
    isFinal: boolean;
}

/** What the company asks each guest for. */
const details = [
    ['last_name', 'name'],
    ['birthday', 'birthday'],
    ['nationality', 'nationality'],
    ['address', 'address'],
    ['email', 'email'],
    ['contact_number', 'contact number'],
    ['whatsapp_number', 'WhatsApp number'],
] as const;

export function BookingGuests({ bookingId, guests, isFinal }: Props) {
    const staying = guests.filter((guest) => guest.state !== 'cancelled').length;

    return (
        <ul className="divide-y rounded-lg border bg-card">
            {guests.map((guest, index) => {
                const path = `/bookings/${bookingId}/guests/${guest.id}`;
                const name = guestName(guest) || `Guest ${index + 1}`;
                const missing = details.filter(([field]) => guest[field] === null).map(([, label]) => label);
                const isCancelled = guest.state === 'cancelled';

                return (
                    <li key={guest.id} className="grid gap-3 px-4 py-3">
                        <div className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
                            <div className="grid gap-1 text-sm">
                                <p className="flex flex-wrap items-center gap-2">
                                    <span className="text-base font-medium">{name}</span>
                                    {guest.is_lead && <Badge variant="secondary">Lead guest</Badge>}
                                    <BookingStatusBadge state={guest.state} />
                                </p>
                                <p className="text-muted-foreground tabular-nums">
                                    {rateName(guest.rate_name)}, {formatPesos(guest.price_centavos)}
                                    {guest.nationality && ` · ${countryName(guest.nationality)}`}
                                </p>
                                {(guest.contact_number || guest.email) && (
                                    <p className="flex flex-wrap gap-x-4">
                                        {guest.contact_number && (
                                            <a
                                                href={telLink(guest.contact_number)}
                                                className="underline underline-offset-4"
                                            >
                                                {guest.contact_number}
                                            </a>
                                        )}
                                        {guest.email && (
                                            <a
                                                href={`mailto:${guest.email}`}
                                                className="break-all underline underline-offset-4"
                                            >
                                                {guest.email}
                                            </a>
                                        )}
                                    </p>
                                )}
                                {guest.state === 'held' && guest.held_until && (
                                    <p>Seat held until {formatDateTime(guest.held_until)}</p>
                                )}
                                {isCancelled && guest.cancelled_at && (
                                    <p className="text-muted-foreground">
                                        Cancelled {formatDateTime(guest.cancelled_at)}. Reason:{' '}
                                        {guest.cancellation_reason}
                                    </p>
                                )}
                                {guest.arrived_at && <p>Arrived {formatDateTime(guest.arrived_at)}</p>}
                                {guest.no_show_at && (
                                    <p>
                                        No-show
                                        {guest.no_show_override_reason &&
                                            `, overridden. Reason: ${guest.no_show_override_reason}`}
                                    </p>
                                )}
                                {!isCancelled && missing.length > 0 && (
                                    <p className="text-muted-foreground">Still needed: {missing.join(', ')}</p>
                                )}
                            </div>
                            {!isCancelled && (
                                <div className="flex flex-wrap gap-2">
                                    <Button variant="outline" asChild>
                                        <Link href={`${path}/edit`} aria-label={`Edit details: ${name}`}>
                                            Edit details
                                        </Link>
                                    </Button>
                                    {!guest.is_lead && (
                                        <>
                                            <Button
                                                type="button"
                                                variant="outline"
                                                aria-label={`Make lead guest: ${name}`}
                                                onClick={() => router.put(`${path}/lead`, {}, { preserveScroll: true })}
                                            >
                                                Make lead guest
                                            </Button>
                                            {!isFinal && staying > 1 && (
                                                <ReasonButton
                                                    label="Cancel guest"
                                                    name={name}
                                                    title={`Cancel ${name}?`}
                                                    description="The seat is free at once. The other guests keep theirs. This can't be undone."
                                                    hint="What the guest told you."
                                                    keep="Keep guest"
                                                    href={`${path}/cancellation`}
                                                />
                                            )}
                                        </>
                                    )}
                                </div>
                            )}
                        </div>
                    </li>
                );
            })}
        </ul>
    );
}

function guestName(guest: Guest): string {
    return [guest.first_name, guest.last_name].filter(Boolean).join(' ');
}
