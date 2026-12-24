import { usePage } from '@inertiajs/react';
import { Check, Phone, X } from 'lucide-react';
import { CheckInBalance } from '@/components/check-in-balance';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { formatPesos, telLink } from '@/lib/format';
import { useMarks } from '@/lib/marks';
import type { Mark, SharedProps } from '@/types';

export interface Balance {
    left_centavos: number;
    /** What the guests say they paid, and the office didn't check yet. */
    waiting_centavos: number;
    /** Why a Manager lets them join anyway. */
    exception_reason: string | null;
}

interface ListedGuest {
    id: number;
    name: string | null;
    is_lead: boolean;
    extras: string[];
    room: string | null;
    waiver: 'signed' | 'missing' | null;
    contact_number: string | null;
    whatsapp_number: string | null;
    mark: Mark | null;
    no_show_override_reason: string | null;
}

export interface ListedBooking {
    id: number;
    reference: string;
    /** Nothing when everything is paid, or when the company keeps its money elsewhere. */
    balance: Balance | null;
    emergency_contact_name: string | null;
    emergency_contact_number: string | null;
    guest_request: string | null;
    guests: ListedGuest[];
    /** Where the guests who haven't signed the waiver do so. */
    waiver_url: string | null;
}

/** The guests of one booking, with buttons to mark who is here. */
export function CheckInBooking({
    booking,
    isOpen,
    canOverride,
}: {
    booking: ListedBooking;
    isOpen: boolean;
    canOverride: boolean;
}) {
    const userId = usePage<SharedProps>().props.auth?.user.id ?? 0;
    const marks = useMarks(userId);
    const left = Math.max(0, (booking.balance?.left_centavos ?? 0) - marks.cashFor(booking.id));
    const owes = booking.balance?.exception_reason ? 0 : left;

    return (
        <li className="grid gap-2">
            <h2 className="text-sm font-semibold tabular-nums">Booking {booking.reference}</h2>
            {booking.guest_request && (
                <p className="max-w-prose break-words whitespace-pre-wrap">
                    <strong className="font-semibold">They ask:</strong> {booking.guest_request}
                </p>
            )}
            <CheckInBalance booking={booking} left={left} isOpen={isOpen} canExcept={canOverride} />
            <ul className="divide-y rounded-lg border bg-card">
                {booking.guests.map((guest) => (
                    <GuestRow key={guest.id} guest={guest} owes={owes} isOpen={isOpen} canOverride={canOverride} />
                ))}
            </ul>
            {booking.waiver_url && (
                <Button variant="outline" className="h-12 w-fit text-base" asChild>
                    <a href={booking.waiver_url}>Let them sign on this phone</a>
                </Button>
            )}
            <EmergencyContact booking={booking} />
        </li>
    );
}

interface GuestRowProps {
    guest: ListedGuest;
    /** What the booking has to pay before this guest can join. */
    owes: number;
    isOpen: boolean;
    canOverride: boolean;
}

function GuestRow({ guest, owes, isOpen, canOverride }: GuestRowProps) {
    const userId = usePage<SharedProps>().props.auth?.user.id ?? 0;
    const marks = useMarks(userId);
    const own = marks.of(guest.id);
    const mark = own ? own.mark : guest.mark;
    const name = guest.name ?? 'No name yet';
    const choose = (chosen: Mark) => {
        if (chosen === 'arrived' && mark !== 'arrived' && owes > 0) {
            marks.refuse(
                guest.id,
                `${formatPesos(owes)} is left to pay. Write down the money first, or ask a Manager.`,
            );
        } else {
            marks.add(guest.id, mark === chosen ? null : chosen);
        }
    };
    const problem = marks.refused[guest.id];

    return (
        <li className="grid gap-3 px-4 py-4">
            <div>
                <p className="text-lg font-semibold">{name}</p>
                {guest.extras.length > 0 && <p>With {guest.extras.join(', ')}</p>}
                {guest.room && <p>Sleeps in {guest.room}</p>}
                {guest.waiver === 'missing' && <p className="font-medium text-destructive">Waiver not signed</p>}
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
                        variant={mark === 'arrived' ? 'default' : 'outline'}
                        className="h-12 text-base"
                        aria-pressed={mark === 'arrived'}
                        aria-label={`Arrived: ${name}`}
                        onClick={() => choose('arrived')}
                    >
                        {mark === 'arrived' && <Check aria-hidden />}
                        Arrived
                    </Button>
                    <Button
                        type="button"
                        variant={mark === 'no_show' ? 'secondary' : 'outline'}
                        className="h-12 text-base aria-pressed:border-foreground aria-pressed:border-2"
                        aria-pressed={mark === 'no_show'}
                        aria-label={`No-show: ${name}`}
                        onClick={() => choose('no_show')}
                    >
                        {mark === 'no_show' && <X aria-hidden />}
                        No-show
                    </Button>
                </div>
            ) : (
                mark && <p className="font-medium">{mark === 'arrived' ? 'Arrived' : 'No-show'}</p>
            )}
            {problem && (
                <p role="alert" className="font-medium text-destructive">
                    {problem}
                </p>
            )}
            {canOverride && !own && mark === 'no_show' && (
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
