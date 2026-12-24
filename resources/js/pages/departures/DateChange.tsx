import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { DateChoices, dateText, type DateAnswer } from '@/components/date-choices';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Notice } from '@/components/notice';
import { leftText } from '@/components/seats-left';
import { Badge } from '@/components/ui/badge';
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
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatTime, zoneName, plural, telLink } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { AnswerKind, Departure, Taken, TripDate } from '@/types';

type OpenDate = TripDate & { seats_left: number };

interface Answer {
    id: number;
    booking_id: number;
    reference: string;
    lead_guest: string | null;
    contact_number: string | null;
    email: string | null;
    email_failed: boolean;
    guests: number;
    answer: AnswerKind;
    is_late: boolean;
    moved_to: TripDate | null;
    answered_at: string | null;
    answered_by: string | null;
}

interface Change {
    status: 'open' | 'finished' | 'withdrawn';
    reason: string;
    answer_by: string;
    offer: TripDate | null;
    can_withdraw: boolean;
    answers: Answer[];
}

interface Props {
    departure: Departure;
    change: Change | null;
    dates: OpenDate[];
    seats: Taken;
    can_ask: boolean;
    /** Bookings without an email address. */
    unreachable: number;
}

export default function DateChange({ departure, change, dates, seats, can_ask, unreachable }: Props) {
    const waiting = change?.answers.filter((answer) => answer.answer === 'waiting').length ?? 0;

    return (
        <PortalLayout
            title={departure.status === 'cancelled' ? 'Answers from guests' : 'Move guests'}
            actions={
                <>
                    {change?.can_withdraw && (
                        <ConfirmButton
                            label="Withdraw"
                            title="Withdraw the date change?"
                            description={`${plural(waiting, 'booking')} that didn't answer will get an email that the trip stays on ${formatDay(departure.departs_on)}.`}
                            href={`/departures/${departure.id}/date-change`}
                            method="delete"
                        />
                    )}
                    <Button variant="outline" asChild>
                        <Link href={`/departures/${departure.id}/edit`}>Back to departure</Link>
                    </Button>
                </>
            }
        >
            <div>
                <p className="font-semibold">{departure.tour_package.title}</p>
                <p className="text-sm text-muted-foreground">
                    {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                    {zoneName(departure.time_zone)}.
                </p>
            </div>
            {change && <Answers change={change} dates={dates} waiting={waiting} />}
            {can_ask && (
                <Ask
                    departure={departure}
                    dates={dates}
                    guests={seats.confirmed + seats.held}
                    unreachable={unreachable}
                />
            )}
            {!change && !can_ask && <p className="text-muted-foreground">There is nobody to ask on this departure.</p>}
        </PortalLayout>
    );
}

function Ask({
    departure,
    dates,
    guests,
    unreachable,
}: {
    departure: Departure;
    dates: OpenDate[];
    guests: number;
    unreachable: number;
}) {
    const form = useForm({ new_departure_id: '', reason: '', answer_by: '' });
    const errors = form.errors as Record<string, string | undefined>;

    if (dates.length === 0) {
        return (
            <Notice>
                No other departure of this package takes bookings.{' '}
                <Link href="/departures/create" className="underline underline-offset-4">
                    Create one
                </Link>{' '}
                and schedule it first.
            </Notice>
        );
    }

    return (
        <form
            className="grid gap-6"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/departures/${departure.id}/date-change`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                });
            }}
        >
            <Section title="Ask to move">
                <p className="max-w-prose text-sm text-muted-foreground">
                    Each booking gets an email with a link to accept, choose another date or take a full refund. Nobody
                    moves without an answer. Until everyone has answered, this departure takes no bookings, and{' '}
                    {plural(guests, 'seat')} on the new date {guests === 1 ? 'is' : 'are'} held.
                </p>
                {unreachable > 0 && (
                    <Notice>
                        {plural(unreachable, 'booking has', 'bookings have')} no email address. Call them and record
                        their answer here.
                    </Notice>
                )}
                {dates.every((date) => date.seats_left < guests) && (
                    <Notice>
                        No other date has {plural(guests, 'free seat')}. Raise the capacity of one, or create another
                        departure.
                    </Notice>
                )}
                <Field
                    id="new_departure_id"
                    label="New date"
                    hint="Departures of the same package. To combine two trips, choose the other one."
                    error={errors.new_departure_id ?? errors.seats}
                >
                    <Select
                        value={form.data.new_departure_id}
                        onValueChange={(id) => form.setData('new_departure_id', id)}
                    >
                        <SelectTrigger
                            id="new_departure_id"
                            className="w-full sm:max-w-md"
                            aria-invalid={errors.new_departure_id || errors.seats ? true : undefined}
                        >
                            <SelectValue placeholder="Choose a date" />
                        </SelectTrigger>
                        <SelectContent>
                            {dates.map((date) => (
                                <SelectItem key={date.id} value={String(date.id)} disabled={date.seats_left < guests}>
                                    {dateText(date)}, {leftText(date.seats_left)}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="reason" label="Reason" hint="Guests see this." error={errors.reason}>
                    <Textarea
                        id="reason"
                        rows={2}
                        required
                        maxLength={500}
                        aria-invalid={errors.reason ? true : undefined}
                        value={form.data.reason}
                        onChange={(event) => form.setData('reason', event.target.value)}
                    />
                </Field>
                <Field
                    id="answer_by"
                    label="Answer before (optional)"
                    hint="Philippine time. Leave it empty to give them 72 hours, or until this trip leaves if that is sooner."
                    error={errors.answer_by}
                >
                    <Input
                        id="answer_by"
                        type="datetime-local"
                        className="sm:max-w-64"
                        aria-invalid={errors.answer_by ? true : undefined}
                        value={form.data.answer_by}
                        onChange={(event) => form.setData('answer_by', event.target.value)}
                    />
                </Field>
                <FieldError message={errors.status} />
                <div>
                    <Button type="submit" disabled={form.data.new_departure_id === '' || form.processing}>
                        Ask the guests
                    </Button>
                </div>
            </Section>
        </form>
    );
}

function Answers({ change, dates, waiting }: { change: Change; dates: OpenDate[]; waiting: number }) {
    return (
        <section className="grid gap-3">
            <h2 className="font-semibold">
                {change.status === 'withdrawn'
                    ? 'The date change was withdrawn'
                    : waiting === 0
                      ? 'Everyone has answered'
                      : `Waiting for ${plural(waiting, 'answer')}`}
            </h2>
            <p className="max-w-prose text-sm text-muted-foreground">
                {change.offer ? `Asked to move to ${dateText(change.offer)}. ` : ''}
                {waiting > 0 && `Asked to answer before ${formatDateTime(change.answer_by)}. `}
                Reason: {change.reason}
            </p>
            <ul className="divide-y rounded-lg border bg-card">
                {change.answers.map((answer) => (
                    <li
                        key={answer.id}
                        className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                    >
                        <div className="grid min-w-0 gap-1">
                            <p className="flex flex-wrap items-center gap-x-2 gap-y-1">
                                <span className="font-medium break-words">{answer.lead_guest ?? 'No name yet'}</span>
                                <Link
                                    href={`/bookings/${answer.booking_id}`}
                                    className="text-muted-foreground tabular-nums underline underline-offset-4"
                                >
                                    {answer.reference}
                                </Link>
                                <AnswerBadge answer={answer} />
                            </p>
                            {answer.answer === 'waiting' ? (
                                <Reach answer={answer} />
                            ) : (
                                <p className="text-muted-foreground">{result(answer)}</p>
                            )}
                        </div>
                        {answer.answer === 'waiting' && (
                            <RecordAnswer
                                answer={answer}
                                offer={change.offer}
                                dates={dates.filter((date) => date.seats_left >= answer.guests)}
                            />
                        )}
                    </li>
                ))}
            </ul>
        </section>
    );
}

function AnswerBadge({ answer }: { answer: Answer }) {
    if (answer.answer === 'waiting') {
        return answer.is_late ? (
            <Badge variant="destructive">No answer in time</Badge>
        ) : (
            <Badge variant="outline">Waiting</Badge>
        );
    }

    return <Badge variant="secondary">{answerNames[answer.answer]}</Badge>;
}

const answerNames: Record<Exclude<AnswerKind, 'waiting'>, string> = {
    accepted: 'Accepted',
    other_date: 'Another date',
    refund: 'Refund',
    cancelled: 'Cancelled',
    no_answer: 'Never answered',
    withdrawn: 'Withdrawn',
};

/** How to reach a guest who hasn't answered, and whether the email got there. */
function Reach({ answer }: { answer: Answer }) {
    return (
        <>
            {answer.email === null && <p>No email address, so call them.</p>}
            {answer.email_failed && <p className="text-destructive">The email wasn&apos;t delivered, so call them.</p>}
            <p className="flex flex-wrap gap-x-3 text-muted-foreground">
                <span className="tabular-nums">{plural(answer.guests, 'guest')}</span>
                {answer.email && <span className="break-all">{answer.email}</span>}
                {answer.contact_number && (
                    <a href={telLink(answer.contact_number)} className="text-foreground underline underline-offset-4">
                        {answer.contact_number}
                    </a>
                )}
            </p>
        </>
    );
}

function result(answer: Answer): string {
    const parts = [
        answer.moved_to && `On ${dateText(answer.moved_to)}`,
        answer.answered_at &&
            `${formatDateTime(answer.answered_at)}${answer.answered_by ? `, recorded by ${answer.answered_by}` : ''}`,
    ];

    return parts.filter(Boolean).join('. ');
}

function RecordAnswer({ answer, offer, dates }: { answer: Answer; offer: TripDate | null; dates: OpenDate[] }) {
    const [open, setOpen] = useState(false);
    const form = useForm<DateAnswer>({ choice: '', departure_id: '', day: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const who = answer.lead_guest ?? answer.reference;

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline" aria-label={`Record answer of ${who}`}>
                    Record answer
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`/date-change-answers/${answer.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setOpen(false),
                        });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>What did {who} choose?</AlertDialogTitle>
                        <AlertDialogDescription>
                            It counts for everyone on the booking, happens at once and can&apos;t be undone.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <DateChoices
                        name={`answer-${answer.id}`}
                        data={form.data}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                        errors={errors}
                        offer={offer}
                        otherDates={dates}
                    />
                    <AlertDialogFooter>
                        <AlertDialogCancel>Not now</AlertDialogCancel>
                        <Button type="submit" disabled={form.data.choice === '' || form.processing}>
                            Save answer
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
