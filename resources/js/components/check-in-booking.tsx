import { router } from '@inertiajs/react';
import { Check, Phone, X } from 'lucide-react';
import { useState } from 'react';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { telLink } from '@/lib/format';
import type { Mark } from '@/types';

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
    reference: string;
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
    return (
        <li className="grid gap-2">
            <h2 className="text-sm font-semibold tabular-nums">Booking {booking.reference}</h2>
            {booking.guest_request && (
                <p className="max-w-prose break-words whitespace-pre-wrap">
                    <strong className="font-semibold">They ask:</strong> {booking.guest_request}
                </p>
            )}
            <ul className="divide-y rounded-lg border bg-card">
                {booking.guests.map((guest) => (
                    <GuestRow key={guest.id} guest={guest} isOpen={isOpen} canOverride={canOverride} />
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
