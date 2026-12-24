import { Link, router, useForm, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { Field, FieldError } from '@/components/field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { usePollWhileVisible } from '@/lib/poll';
import type { GuestEmail, Message, SharedProps } from '@/types';

interface Person {
    id: number;
    name: string;
}

interface OfficeMessage extends Message {
    author: string | null;
    email_status: GuestEmail['status'] | null;
}

interface Props {
    conversation: {
        id: number;
        reference: string;
        name: string;
        email: string;
        subject: string;
        booking_reference: string | null;
        /** They asked for a trip for only their group. */
        is_trip_request: boolean;
        status: 'open' | 'resolved';
        is_waiting: boolean;
        assignee: Person | null;
        created_at: string;
    };
    /** The booking with the reference that the customer typed. */
    booking: { id: number; lead_guest: string | null; is_theirs: boolean } | null;
    messages: OfficeMessage[];
    people: Person[];
}

const deliveries: Record<GuestEmail['status'], string> = {
    queued: 'Email on its way',
    sent: 'Emailed',
    failed: 'Email not delivered',
    skipped: 'Read on the site',
};

export default function Show({ conversation, booking, messages, people }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const isOpen = conversation.status === 'open';
    const address = `/messages/${conversation.id}`;
    usePollWhileVisible(6, ['messages', 'conversation', 'auth']);

    return (
        <PortalLayout
            title={conversation.subject}
            back={{ href: '/messages', label: 'messages' }}
            actions={
                <Button
                    variant="outline"
                    onClick={() =>
                        router.visit(`${address}/resolution`, {
                            method: isOpen ? 'post' : 'delete',
                            preserveScroll: true,
                        })
                    }
                >
                    {isOpen ? 'Mark as resolved' : 'Reopen'}
                </Button>
            }
        >
            <FieldError message={errors.status} />
            <div className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_18rem]">
                <div className="grid min-w-0 content-start gap-6">
                    <div role="log" aria-label="Messages">
                        <ol className="grid gap-3">
                            {messages.map((message) => (
                                <OneMessage key={message.id} message={message} customer={conversation.name} />
                            ))}
                        </ol>
                    </div>
                    {isOpen ? (
                        <Writer
                            id="answer"
                            label="Answer"
                            hint="The customer sees this on the site, and gets it by email if they aren't there."
                            action={`${address}/answers`}
                            button="Send answer"
                            rows={5}
                        />
                    ) : (
                        <p className="text-sm text-muted-foreground">
                            This conversation is resolved. It opens again when you reopen it or the customer writes
                            back.
                        </p>
                    )}
                </div>
                <div className="grid content-start gap-6">
                    {conversation.is_trip_request && (
                        <section aria-labelledby="private" className="grid gap-3 rounded-lg border bg-card p-4 text-sm">
                            <h2 id="private" className="text-base font-semibold">
                                Private trip
                            </h2>
                            <p>Plan it with your price and send them its link. Only people with the link can book.</p>
                            <Button asChild variant="outline" className="w-fit">
                                <Link href={`/departures/create?conversation=${conversation.id}`}>Plan this trip</Link>
                            </Button>
                        </section>
                    )}
                    <section aria-labelledby="customer" className="grid gap-1 text-sm">
                        <h2 id="customer" className="text-base font-semibold">
                            {conversation.name}
                        </h2>
                        <p className="break-all">{conversation.email}</p>
                        <p className="text-muted-foreground">
                            {conversation.reference}, since {formatDateTime(conversation.created_at)}
                        </p>
                        {booking && (
                            <p className="mt-2">
                                <Link
                                    href={`/bookings/${booking.id}`}
                                    className="font-medium underline underline-offset-4"
                                >
                                    Booking {conversation.booking_reference}
                                </Link>
                                {booking.lead_guest && ` for ${booking.lead_guest}`}
                            </p>
                        )}
                        {booking && !booking.is_theirs && (
                            <p>
                                This email address isn't on that booking. Check who they are before you tell them
                                anything about it.
                            </p>
                        )}
                        {!booking && conversation.booking_reference && (
                            <p className="mt-2">They typed {conversation.booking_reference}, which is no booking.</p>
                        )}
                    </section>
                    <Assignee
                        key={conversation.assignee?.id ?? 0}
                        current={conversation.assignee}
                        people={people}
                        action={`${address}/assignment`}
                    />
                    <Writer
                        id="note"
                        label="Private note"
                        hint="Only staff see notes."
                        action={`${address}/notes`}
                        button="Add note"
                        rows={3}
                    />
                </div>
            </div>
        </PortalLayout>
    );
}

function OneMessage({ message, customer }: { message: OfficeMessage; customer: string }) {
    const isNote = message.kind === 'note';

    return (
        <li
            className={cn(
                'grid gap-1 rounded-lg border px-4 py-3 text-sm',
                message.kind === 'customer' && 'bg-card',
                message.kind === 'answer' && 'bg-secondary',
                isNote && 'border-dashed',
            )}
        >
            <p className="flex flex-wrap items-center gap-x-3 gap-y-1">
                <span className="font-medium">
                    {message.kind === 'customer' ? customer : (message.author ?? 'Someone who left')}
                </span>
                <span className="text-muted-foreground">{formatDateTime(message.created_at)}</span>
                {isNote && <Badge variant="outline">Private note</Badge>}
                {message.email_status && (
                    <Badge variant={message.email_status === 'failed' ? 'destructive' : 'outline'}>
                        {deliveries[message.email_status]}
                    </Badge>
                )}
            </p>
            <p className="break-words whitespace-pre-wrap">{message.body}</p>
            {message.email_status === 'failed' && (
                <Button
                    type="button"
                    variant="outline"
                    className="mt-1 w-fit"
                    onClick={() => router.post(`/answers/${message.id}/retry`, {}, { preserveScroll: true })}
                >
                    Send again
                </Button>
            )}
        </li>
    );
}

interface WriterProps {
    id: string;
    label: string;
    hint: string;
    action: string;
    button: string;
    rows: number;
}

function Writer({ id, label, hint, action, button, rows }: WriterProps) {
    const form = useForm({ text: '' });

    return (
        <form
            className="grid gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action, {
                    preserveScroll: true,
                    onSuccess: () => form.reset(),
                    onError: focusFirstError,
                });
            }}
        >
            <Field id={id} label={label} hint={hint} error={form.errors.text}>
                <Textarea
                    id={id}
                    rows={rows}
                    required
                    maxLength={5000}
                    aria-invalid={form.errors.text ? true : undefined}
                    value={form.data.text}
                    onChange={(event) => form.setData('text', event.target.value)}
                />
            </Field>
            <Button
                type="submit"
                variant={id === 'answer' ? 'default' : 'outline'}
                className="w-fit"
                disabled={form.processing}
            >
                {button}
            </Button>
        </form>
    );
}

function Assignee({ current, people, action }: { current: Person | null; people: Person[]; action: string }) {
    const form = useForm({ user_id: null as number | null });
    // Whoever left keeps their name here until someone else is chosen...
    const options = current && !people.some((person) => person.id === current.id) ? [current, ...people] : people;

    return (
        <div className="grid gap-2">
            <Label htmlFor="assignee">Looked after by</Label>
            <Select
                value={String(current?.id ?? 'nobody')}
                disabled={form.processing}
                onValueChange={(value) => {
                    form.transform(() => ({ user_id: value === 'nobody' ? null : Number(value) }));
                    form.put(action, { preserveScroll: true });
                }}
            >
                <SelectTrigger id="assignee" className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectItem value="nobody">Nobody yet</SelectItem>
                    {options.map((person) => (
                        <SelectItem key={person.id} value={String(person.id)}>
                            {person.name}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            <FieldError message={form.errors.user_id} />
        </div>
    );
}
