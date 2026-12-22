import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import { FieldError } from '@/components/field';
import { HoldUntil, OverCapacityReason } from '@/components/seat-fields';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';

interface Props {
    action: 'confirm' | 'hold';
    booking: { id: number; reference: string };
    /** Guests whose hold ran out, so their seats must still be free. */
    needsSeats: number;
    seatsLeft: number;
}

/** Confirm a booking's seats, or hold them until another time. */
export function SeatDialog({ action, booking, needsSeats, seatsLeft }: Props) {
    const [open, setOpen] = useState(false);
    const form = useForm({ hold_until: '', over_capacity_reason: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const isConfirming = action === 'confirm';
    const label = isConfirming ? 'Confirm booking' : 'Change deadline';

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button type="button" variant={isConfirming ? 'default' : 'outline'}>
                    {label}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        const options = { preserveScroll: true, onSuccess: () => setOpen(false) };

                        if (isConfirming) {
                            form.post(`/bookings/${booking.id}/confirmation`, options);
                        } else {
                            form.put(`/bookings/${booking.id}/hold`, options);
                        }
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {isConfirming
                                ? `Confirm booking ${booking.reference}?`
                                : `Hold the seats of ${booking.reference} until when?`}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {isConfirming
                                ? 'The guests keep their seats until someone cancels.'
                                : "The seats are freed at this time if nobody confirms. A hold can't pass the booking cutoff."}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    {!isConfirming && (
                        <HoldUntil
                            required
                            value={form.data.hold_until}
                            onChange={(until) => form.setData('hold_until', until)}
                            error={errors.hold_until}
                            hint="Philippine time."
                        />
                    )}
                    <FieldError message={errors.seats} />
                    {(needsSeats > Math.max(seatsLeft, 0) || errors.seats) && (
                        <OverCapacityReason
                            value={form.data.over_capacity_reason}
                            onChange={(reason) => form.setData('over_capacity_reason', reason)}
                            error={errors.over_capacity_reason}
                        />
                    )}
                    <FieldError message={errors.status} />
                    <AlertDialogFooter>
                        <AlertDialogCancel>Not now</AlertDialogCancel>
                        <Button type="submit" disabled={form.processing}>
                            {isConfirming ? 'Confirm booking' : 'Hold seats'}
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
