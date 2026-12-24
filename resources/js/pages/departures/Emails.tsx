import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { BookingStatusBadge } from '@/components/booking-status';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatTime, zoneName, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Departure, SeatState } from '@/types';

interface EmailBooking {
    id: number;
    reference: string;
    lead_guest: string | null;
    guests: number;
    state: SeatState;
    recipient: string | null;
    confirmation_sent_at: string | null;
}

interface Props {
    departure: Departure;
    bookings: EmailBooking[];
    takes_bookings: boolean;
}

export default function Emails({ departure, bookings, takes_bookings }: Props) {
    const [chosen, setChosen] = useState(() =>
        bookings.filter((booking) => booking.recipient && booking.state === 'confirmed').map((booking) => booking.id),
    );
    const selected = bookings.filter((booking) => chosen.includes(booking.id));
    const everyone = bookings.filter((booking) => booking.recipient);

    return (
        <PortalLayout
            title="Email guests"
            actions={
                <Button variant="outline" asChild>
                    <Link href={`/departures/${departure.id}/edit`}>Back to departure</Link>
                </Button>
            }
        >
            <div>
                <p className="font-semibold">{departure.tour_package.title}</p>
                <p className="text-sm text-muted-foreground">
                    {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                    {zoneName(departure.time_zone)}.
                </p>
            </div>
            {bookings.length === 0 ? (
                <p className="text-muted-foreground">There are no bookings to write to.</p>
            ) : (
                <>
                    <Section title="Who gets it">
                        <fieldset className="grid gap-3">
                            <legend className="sr-only">Bookings to write to</legend>
                            <div className="flex flex-wrap items-center gap-2">
                                <Button
                                    type="button"
                                    variant="outline"
                                    onClick={() => setChosen(everyone.map((booking) => booking.id))}
                                >
                                    Choose all
                                </Button>
                                <Button type="button" variant="outline" onClick={() => setChosen([])}>
                                    Choose none
                                </Button>
                                <p role="status" className="text-sm text-muted-foreground tabular-nums">
                                    {plural(selected.length, 'booking')} chosen
                                </p>
                            </div>
                            <ul className="divide-y rounded-lg border bg-card">
                                {bookings.map((booking) => (
                                    <li key={booking.id} className="px-4 py-1">
                                        <Label className="min-h-11 gap-3 font-normal">
                                            <Checkbox
                                                checked={chosen.includes(booking.id)}
                                                disabled={!booking.recipient}
                                                aria-describedby={`booking-${booking.id}`}
                                                onCheckedChange={(checked) =>
                                                    setChosen(
                                                        checked === true
                                                            ? [...chosen, booking.id]
                                                            : chosen.filter((id) => id !== booking.id),
                                                    )
                                                }
                                            />
                                            <span className="min-w-0 font-medium break-words">
                                                {booking.lead_guest ?? 'No name yet'}
                                            </span>
                                            <span className="text-muted-foreground tabular-nums">
                                                {booking.reference}
                                            </span>
                                            <span className="ml-auto">
                                                <BookingStatusBadge state={booking.state} />
                                            </span>
                                        </Label>
                                        <p
                                            id={`booking-${booking.id}`}
                                            className="ml-7 pb-2 text-sm break-words text-muted-foreground"
                                        >
                                            {booking.recipient ?? (
                                                <>
                                                    No email address, so nothing can be sent.{' '}
                                                    <Link
                                                        href={`/bookings/${booking.id}`}
                                                        className="text-foreground underline underline-offset-4"
                                                    >
                                                        Add one
                                                    </Link>
                                                </>
                                            )}
                                            {booking.confirmation_sent_at &&
                                                `. Got a confirmation ${formatDateTime(booking.confirmation_sent_at)}`}
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        </fieldset>
                    </Section>
                    {takes_bookings && <Confirmations departureId={departure.id} selected={selected} />}
                    <Message departureId={departure.id} selected={selected} />
                </>
            )}
        </PortalLayout>
    );
}

/** Only confirmed bookings get this. It says who is left out before anything is sent. */
function Confirmations({ departureId, selected }: { departureId: number; selected: EmailBooking[] }) {
    const form = useForm({ again: false });
    const errors = form.errors as Record<string, string | undefined>;
    const confirmed = selected.filter((booking) => booking.state === 'confirmed');
    const had = confirmed.filter((booking) => booking.confirmation_sent_at);
    const count = form.data.again ? confirmed.length : confirmed.length - had.length;
    const waiting = selected.length - confirmed.length;

    form.transform((data) => ({ ...data, booking_ids: selected.map((booking) => booking.id) }));

    return (
        <Section title="Confirmation">
            <p className="max-w-prose text-sm text-muted-foreground">
                Says the booking is confirmed, with the trip&apos;s date, meeting point, guests, total and your terms.
            </p>
            {waiting > 0 && (
                <p className="text-sm">
                    Left out, because they aren&apos;t confirmed:{' '}
                    {selected
                        .filter((booking) => booking.state !== 'confirmed')
                        .map((booking) => booking.reference)
                        .join(', ')}
                </p>
            )}
            {had.length > 0 && (
                <Label className="min-h-11 gap-3 font-normal">
                    <Checkbox
                        checked={form.data.again}
                        onCheckedChange={(checked) => form.setData('again', checked === true)}
                    />
                    Send it again to {plural(had.length, 'booking')} that already got one
                </Label>
            )}
            <FieldError message={errors.booking_ids} />
            <div>
                <Button
                    type="button"
                    variant="outline"
                    disabled={count === 0 || form.processing}
                    onClick={() =>
                        form.post(`/departures/${departureId}/confirmation-emails`, {
                            preserveScroll: true,
                            onSuccess: () => form.setData('again', false),
                        })
                    }
                >
                    {count === 0 ? 'Nobody to send it to' : `Send ${plural(count, 'confirmation')}`}
                </Button>
            </div>
        </Section>
    );
}

function Message({ departureId, selected }: { departureId: number; selected: EmailBooking[] }) {
    const form = useForm({ subject: '', message: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const [asking, setAsking] = useState(false);

    form.transform((data) => ({ ...data, booking_ids: selected.map((booking) => booking.id) }));

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                setAsking(true);
            }}
        >
            <Section title="Message">
                <Field id="subject" label="Subject" error={errors.subject}>
                    <Input
                        id="subject"
                        required
                        maxLength={150}
                        aria-invalid={errors.subject ? true : undefined}
                        value={form.data.subject}
                        onChange={(event) => form.setData('subject', event.target.value)}
                    />
                </Field>
                <Field
                    id="message"
                    label="Message"
                    hint="Each booking gets its own email with the guest's name, the booking reference and the trip. Nobody sees another guest's address."
                    error={errors.message}
                >
                    <Textarea
                        id="message"
                        rows={6}
                        required
                        maxLength={5000}
                        aria-invalid={errors.message ? true : undefined}
                        value={form.data.message}
                        onChange={(event) => form.setData('message', event.target.value)}
                    />
                </Field>
                <FieldError message={errors.booking_ids} />
                <div>
                    <Button type="submit" variant="outline" disabled={selected.length === 0 || form.processing}>
                        Send message
                    </Button>
                </div>
            </Section>
            <AlertDialog open={asking} onOpenChange={setAsking}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Send this to {plural(selected.length, 'booking')}?</AlertDialogTitle>
                        <AlertDialogDescription>
                            {selected.map((booking) => booking.lead_guest ?? booking.reference).join(', ')}. An email
                            can&apos;t be taken back.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Go back</AlertDialogCancel>
                        <Button
                            type="button"
                            disabled={form.processing}
                            onClick={() =>
                                form.post(`/departures/${departureId}/messages`, {
                                    preserveScroll: true,
                                    onSuccess: () => form.reset(),
                                    onError: focusFirstError,
                                    onFinish: () => setAsking(false),
                                })
                            }
                        >
                            Send
                        </Button>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </form>
    );
}
