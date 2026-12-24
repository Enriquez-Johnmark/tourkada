import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';

interface FoundBooking {
    id: number;
    reference: string;
    title: string;
    departs_on: string;
    /** Whose details would go. */
    guests: string[];
    is_over: boolean;
    is_deleted: boolean;
    has_review: boolean;
}

interface FoundConversation {
    id: number;
    reference: string;
    subject: string;
    last_message_at: string;
}

interface Props {
    /** How long guests' details stay after their trip. Empty when nothing is deleted by itself. */
    months: number | null;
    search: string;
    bookings: FoundBooking[];
    conversations: FoundConversation[];
    /** Trips whose waiting list has their address. */
    waiting: { id: number; title: string; departs_on: string }[];
    /** Trips whose first date they want to hear about. */
    wishes: { id: number; title: string }[];
    /** Gift vouchers that they bought. */
    vouchers: { id: number; reference: string; amount_centavos: number; is_waiting: boolean }[];
    /** They asked for the news. */
    gets_news: boolean;
}

export default function GuestDetails(props: Props) {
    const { months, search, bookings, conversations, waiting, wishes, vouchers, gets_news } = props;
    const hasFound =
        bookings.length + conversations.length + waiting.length + wishes.length + vouchers.length > 0 || gets_news;
    const canDelete =
        waiting.length > 0 ||
        wishes.length > 0 ||
        gets_news ||
        conversations.length > 0 ||
        vouchers.some((voucher) => !voucher.is_waiting) ||
        bookings.some((booking) => booking.has_review || (booking.is_over && !booking.is_deleted));

    return (
        <PortalLayout isForm title="Guests' details" back={{ href: '/settings', label: 'settings' }}>
            <PeriodForm months={months} />
            <h2 className="pt-4 font-semibold">Find what you keep about one person</h2>
            <div className="grid max-w-prose gap-3">
                <p>
                    For a guest who asks what you keep about them, or asks you to delete it. First make sure that the
                    request really comes from them.
                </p>
                <p className="text-sm text-muted-foreground">
                    An email address finds everything of one person. If they led a booking, that includes everyone on
                    it. A reference finds one booking.
                </p>
            </div>
            <SearchForm href="/settings/guest-details" search={search} label="Email address or booking reference" />
            {search !== '' && !hasFound && (
                <p role="status" className="text-muted-foreground">
                    Nothing is kept under “{search}”. Check the spelling, or try the booking reference.
                </p>
            )}
            {bookings.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Bookings</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {bookings.map((booking) => (
                            <li key={booking.id} className="grid gap-1 px-4 py-3">
                                <p className="flex flex-wrap gap-x-3">
                                    <Link
                                        href={`/bookings/${booking.id}`}
                                        className="font-semibold tabular-nums underline-offset-4 hover:underline"
                                    >
                                        {booking.reference}
                                    </Link>
                                    <span className="min-w-0 break-words">
                                        {booking.title}, {formatDay(booking.departs_on)}
                                    </span>
                                </p>
                                <p className="text-sm break-words text-muted-foreground">
                                    {booking.is_deleted ? 'Details already deleted.' : booking.guests.join(', ')}
                                </p>
                                {booking.has_review && (
                                    <p className="text-sm">Their review of the trip is deleted too.</p>
                                )}
                                {!booking.is_over && !booking.is_deleted && (
                                    <p className="text-sm">
                                        This trip isn't over, so the details stay. Cancel the booking first to delete
                                        them now.
                                    </p>
                                )}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {conversations.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Conversations</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {conversations.map((conversation) => (
                            <li key={conversation.id} className="grid gap-1 px-4 py-3">
                                <Link
                                    href={`/messages/${conversation.id}`}
                                    className="font-semibold break-words underline-offset-4 hover:underline"
                                >
                                    {conversation.subject}
                                </Link>
                                <p className="text-sm text-muted-foreground tabular-nums">
                                    {conversation.reference}, last message{' '}
                                    {formatDateTime(conversation.last_message_at)}
                                </p>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {vouchers.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Gift vouchers they bought</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {vouchers.map(({ id, reference, amount_centavos, is_waiting }) => (
                            <li key={id} className="grid gap-1 px-4 py-3">
                                <p>
                                    <Link
                                        href={`/vouchers/${id}`}
                                        className="font-semibold tabular-nums underline-offset-4 hover:underline"
                                    >
                                        {reference}
                                    </Link>
                                    , {formatPesos(amount_centavos)}
                                </p>
                                <p className="text-sm text-muted-foreground">
                                    {is_waiting
                                        ? 'Check its payment first. Until then, the details stay.'
                                        : 'The voucher still works after its details are deleted.'}
                                </p>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {waiting.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Waiting lists</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {waiting.map(({ id, title, departs_on }) => (
                            <li key={id} className="px-4 py-3 break-words">
                                {title}, {formatDay(departs_on)}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {wishes.map(({ id, title }) => (
                <p key={id}>They want to hear when {title} has a date.</p>
            ))}
            {gets_news && <p>They asked for your news by email.</p>}
            {hasFound && (
                <div className="flex flex-wrap gap-3">
                    <Button variant="outline" asChild>
                        <a href={`/settings/guest-details/download?search=${encodeURIComponent(search)}`}>
                            Download a copy
                        </a>
                    </Button>
                    {canDelete && (
                        <ConfirmButton
                            label="Delete details"
                            title="Delete these details?"
                            description="Names, birthdays, addresses, emails, phone numbers and messages are gone for good. The booking keeps its reference, dates, prices and nationalities for your reports. This can't be undone."
                            href="/settings/guest-details"
                            method="delete"
                            data={{ search }}
                            variant="destructive"
                        />
                    )}
                </div>
            )}
        </PortalLayout>
    );
}

function PeriodForm({ months }: { months: number | null }) {
    const { data, setData, put, processing, errors } = useForm({ guest_details_months: months });

    return (
        <form
            className="grid max-w-prose justify-items-start gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                put('/settings/guest-details', { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <Field
                id="guest_details_months"
                label="Delete details after"
                hint="Names, birthdays, contact details and messages are deleted this long after the trip, and can't be brought back. Prices, dates and nationalities stay for your reports."
                error={errors.guest_details_months}
            >
                <Select
                    value={String(data.guest_details_months ?? 'never')}
                    onValueChange={(value) => setData('guest_details_months', value === 'never' ? null : Number(value))}
                >
                    <SelectTrigger
                        id="guest_details_months"
                        className="w-full sm:max-w-xs"
                        aria-invalid={errors.guest_details_months ? true : undefined}
                    >
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value="never">Keep until someone deletes them</SelectItem>
                        {[1, 2, 3, 5, 10].map((years) => (
                            <SelectItem key={years} value={String(years * 12)}>
                                {plural(years, 'year')}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            </Field>
            <Button type="submit" variant="outline" disabled={processing}>
                Save
            </Button>
        </form>
    );
}
