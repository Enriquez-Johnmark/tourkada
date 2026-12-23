import { Link, router } from '@inertiajs/react';
import { CircleCheck, CircleX } from 'lucide-react';
import { useState } from 'react';
import { CheckInBooking, type ListedBooking } from '@/components/check-in-booking';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay } from '@/lib/format';

type Refusal =
    | { kind: 'unknown' | 'not_yours' | 'cancelled' | 'unconfirmed' }
    | { kind: 'early' | 'over'; departs_on: string };

interface Props {
    reference: string;
    refusal: Refusal | null;
    ticket: { departure_id: number; title: string; booking: ListedBooking } | null;
    is_manager: boolean;
}

/** What a scanned ticket says, readable at arm's length in the sun. */
export default function TicketCheck({ reference, refusal, ticket, is_manager }: Props) {
    const [typed, setTyped] = useState('');

    return (
        <PortalLayout
            title={reference ? `Ticket ${reference}` : 'Check a ticket'}
            actions={
                <Button variant="outline" asChild>
                    <Link href={ticket ? `/departures/${ticket.departure_id}/check-in` : '/portal'}>
                        {ticket ? 'All guests of this trip' : 'All departures'}
                    </Link>
                </Button>
            }
        >
            {refusal && (
                <div role="alert" className="grid gap-2 rounded-lg border-2 border-destructive bg-card px-4 py-5">
                    <p className="flex items-center gap-3 text-2xl font-semibold">
                        <CircleX aria-hidden className="size-8 shrink-0 text-destructive" />
                        Not valid now
                    </p>
                    <p className="text-lg">{reasonOf(refusal)}</p>
                </div>
            )}
            {ticket && (
                <>
                    <div className="grid gap-2 rounded-lg border-2 border-foreground bg-card px-4 py-5">
                        <p className="flex items-center gap-3 text-2xl font-semibold">
                            <CircleCheck aria-hidden className="size-8 shrink-0" />
                            Good for this trip
                        </p>
                        <p className="text-lg">{ticket.title}. Mark who is here.</p>
                    </div>
                    <ul>
                        <CheckInBooking booking={ticket.booking} isOpen canOverride={is_manager} />
                    </ul>
                </>
            )}
            <form
                className="grid max-w-md gap-3 border-t pt-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    router.get('/ticket-checks', { reference: typed }, { onSuccess: () => setTyped('') });
                }}
            >
                <Field
                    id="reference"
                    label={reference ? 'Another ticket' : 'Reference on the ticket'}
                    hint="Or point your phone's camera at the code. It opens here, because you're signed in."
                >
                    <div className="flex gap-2">
                        <Input
                            id="reference"
                            className="h-12 text-lg uppercase tabular-nums"
                            required
                            maxLength={20}
                            autoComplete="off"
                            autoCapitalize="characters"
                            value={typed}
                            onChange={(event) => setTyped(event.target.value)}
                        />
                        <Button type="submit" className="h-12 px-5 text-base">
                            Check
                        </Button>
                    </div>
                </Field>
            </form>
        </PortalLayout>
    );
}

function reasonOf(refusal: Refusal): string {
    switch (refusal.kind) {
        case 'unknown':
            return "We have no booking with this reference. The ticket isn't ours.";
        case 'not_yours':
            return "This ticket is for a trip you don't run now. Ask the office.";
        case 'cancelled':
            return 'This booking is cancelled.';
        case 'unconfirmed':
            return 'The office never confirmed this booking. Ask a Manager.';
        case 'early':
            return `This ticket is for another date: ${formatDay(refusal.departs_on)}.`;
        case 'over':
            return `This ticket was for ${formatDay(refusal.departs_on)}. That trip is over.`;
    }
}
