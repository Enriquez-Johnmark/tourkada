import { useForm } from '@inertiajs/react';
import { DateChoices, dateText, type DateAnswer } from '@/components/date-choices';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { formatDateTime, plural, telLink } from '@/lib/format';
import type { AnswerKind, TripDate } from '@/types';

interface Props {
    /** The signed address of this page, which also takes the answer. */
    action: string;
    answer: AnswerKind;
    company: { contact_email: string | null; contact_phone: string | null };
    reference: string;
    title: string;
    guests: number;
    trip: TripDate;
    offer: TripDate | null;
    reason: string;
    answer_by: string;
    other_dates: TripDate[];
}

export default function DateChange(props: Props) {
    const { answer, company, reference, title, guests, trip, offer, reason, answer_by } = props;
    const isWaiting = answer === 'waiting';

    return (
        <AuthLayout
            title={isWaiting ? question(offer) : outcome(answer, trip)}
            description={`${title}. Booking ${reference}${isWaiting ? `, ${plural(guests, 'guest')}` : ''}.`}
        >
            {isWaiting ? (
                <>
                    <dl className="grid gap-3 rounded-lg border bg-card px-4 py-3 text-sm">
                        <Fact label="Original date">{dateText(trip)}</Fact>
                        <Fact label="Reason">{reason}</Fact>
                        {offer && <Fact label="Please answer before">{formatDateTime(answer_by)}</Fact>}
                    </dl>
                    <AnswerForm {...props} />
                </>
            ) : (
                <p className="text-sm">{nextStep(answer)}</p>
            )}
            {(company.contact_email || company.contact_phone) && (
                <p className="text-sm text-muted-foreground">
                    Questions? Contact us
                    {company.contact_phone && (
                        <>
                            {' at '}
                            <a href={telLink(company.contact_phone)} className="text-foreground underline">
                                {company.contact_phone}
                            </a>
                        </>
                    )}
                    {company.contact_email && (
                        <>
                            {company.contact_phone ? ' or ' : ' at '}
                            <a href={`mailto:${company.contact_email}`} className="break-all text-foreground underline">
                                {company.contact_email}
                            </a>
                        </>
                    )}
                    .
                </p>
            )}
            <p className="text-xs text-muted-foreground">Times are Philippine time.</p>
        </AuthLayout>
    );
}

function AnswerForm({ action, offer, other_dates }: Props) {
    const form = useForm<DateAnswer>({ choice: '', departure_id: '', day: '' });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action);
            }}
        >
            <DateChoices
                name="answer"
                data={form.data}
                onChange={(changes) => form.setData({ ...form.data, ...changes })}
                errors={errors}
                offer={offer}
                otherDates={other_dates}
            />
            <Button type="submit" size="lg" disabled={form.data.choice === '' || form.processing}>
                Send my answer
            </Button>
            <p className="text-sm text-muted-foreground">
                Your answer counts for everyone on the booking, and you can give it once.
            </p>
        </form>
    );
}

function Fact({ label, children }: { label: string; children: string }) {
    return (
        <div>
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="break-words">{children}</dd>
        </div>
    );
}

function question(offer: TripDate | null): string {
    return offer ? 'Can your trip move to another date?' : 'Your trip was called off. What would you like?';
}

function outcome(answer: AnswerKind, trip: TripDate): string {
    switch (answer) {
        case 'accepted':
        case 'other_date':
            return `Your trip is on ${dateText(trip)}`;
        case 'refund':
        case 'no_answer':
        case 'cancelled':
            return 'Your booking is cancelled';
        default:
            return 'You don’t have to answer any more';
    }
}

function nextStep(answer: AnswerKind): string {
    switch (answer) {
        case 'accepted':
        case 'other_date':
            return 'Thank you. Your booking has moved at no extra cost.';
        case 'refund':
        case 'no_answer':
            return 'There is no cancellation fee, and everything you paid is refunded. We’ll contact you about it.';
        case 'cancelled':
            return 'This booking was cancelled, so there is nothing to answer.';
        default:
            return 'We took this question back. Your latest email from us says what happens with your trip.';
    }
}
