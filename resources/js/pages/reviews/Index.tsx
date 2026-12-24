import { Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { RadioChoice } from '@/components/radio-choice';
import { Stars } from '@/components/stars';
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
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, hiddenReasons, plural } from '@/lib/format';
import type { HiddenBecause, Paginated, Score, SharedProps } from '@/types';

type Show = 'all' | 'unanswered' | 'hidden';

interface Review {
    id: number;
    rating: number;
    author: string;
    body: string | null;
    reply: string | null;
    replied_at: string | null;
    hidden_because: HiddenBecause | null;
    created_at: string;
    travelled_on: string;
    trip: string;
    booking: { id: number; reference: string };
}

interface Props {
    reviews: Paginated<Review>;
    show: Show;
    score: Score | null;
    is_asking: boolean;
}

const nothing: Record<Show, string> = {
    all: 'No guest has written a review yet.',
    unanswered: 'Every review has a reply.',
    hidden: 'No review is off the site.',
};

export default function Index({ reviews, show, score, is_asking }: Props) {
    const { auth, errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;

    return (
        <PortalLayout
            title="Reviews"
            actions={
                score && (
                    <Button asChild variant="outline">
                        <a href="/reviews">See them on the site</a>
                    </Button>
                )
            }
        >
            {score && (
                <p className="flex flex-wrap items-center gap-3">
                    <Stars rating={score.average} />
                    <span>
                        <span className="font-semibold tabular-nums">{score.average.toFixed(1)}</span> from{' '}
                        {plural(score.count, 'review')} on the site
                    </span>
                </p>
            )}
            {!is_asking && (
                <p className="max-w-prose rounded-md border bg-card px-3 py-2 text-sm">
                    Guests aren't asked for a review yet.{' '}
                    {auth?.can.manage_company ? (
                        <>
                            Turn it on in{' '}
                            <Link href="/settings/site/features" className="underline underline-offset-4">
                                Settings
                            </Link>
                            , and everyone who travelled gets one email the day after their trip.
                        </>
                    ) : (
                        'An Admin can turn it on in Settings.'
                    )}
                </p>
            )}
            <FilterTabs
                label="Reviews to show"
                current={show}
                options={[
                    { value: 'all', label: 'All' },
                    { value: 'unanswered', label: 'Without a reply' },
                    { value: 'hidden', label: 'Off the site' },
                ]}
                href={(value) => (value === 'all' ? '/guest-reviews' : `/guest-reviews?show=${value}`)}
            />
            <FieldError message={errors.status} />
            {reviews.data.length === 0 ? (
                <p className="text-muted-foreground">{nothing[show]}</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {reviews.data.map((review) => (
                        <Row key={review.id} review={review} />
                    ))}
                </ul>
            )}
            <Pagination page={reviews} />
            <p className="max-w-prose text-sm text-muted-foreground">
                Guests can change or delete their review for 60 days. A low rating is never a reason to take one off the
                site: reply to it instead. Times are Philippine time.
            </p>
        </PortalLayout>
    );
}

function Row({ review }: { review: Review }) {
    const [isReplying, setIsReplying] = useState(false);
    const path = `/guest-reviews/${review.id}`;
    const about = `${review.author}, ${review.booking.reference}`;

    return (
        <li className="grid gap-3 px-4 py-4">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                <Stars rating={review.rating} className="h-4" />
                <span className="font-semibold break-words">{review.author}</span>
                {review.hidden_because && (
                    <Badge variant="outline">Off the site: {hiddenReasons[review.hidden_because].toLowerCase()}</Badge>
                )}
            </div>
            {review.body ? (
                <p className="max-w-prose break-words whitespace-pre-line">{review.body}</p>
            ) : (
                <p className="text-sm text-muted-foreground">Only a rating, without words.</p>
            )}
            <p className="text-sm text-muted-foreground">
                {review.trip}, {formatDay(review.travelled_on)}. Booking{' '}
                <Link
                    href={`/bookings/${review.booking.id}`}
                    className="text-foreground tabular-nums underline underline-offset-4"
                >
                    {review.booking.reference}
                </Link>
                . Written {formatDateTime(review.created_at)}.
            </p>
            {review.reply && !isReplying && (
                <div className="grid max-w-prose gap-1 rounded-md bg-muted px-3 py-2 text-sm">
                    <p className="font-medium">
                        Your reply{review.replied_at && `, ${formatDateTime(review.replied_at)}`}
                    </p>
                    <p className="break-words whitespace-pre-line">{review.reply}</p>
                </div>
            )}
            {isReplying ? (
                <Reply path={path} review={review} onClose={() => setIsReplying(false)} />
            ) : (
                <div className="flex flex-wrap gap-2">
                    <Button
                        type="button"
                        variant="outline"
                        aria-label={`${review.reply ? 'Edit reply' : 'Reply'}: ${about}`}
                        onClick={() => setIsReplying(true)}
                    >
                        {review.reply ? 'Edit reply' : 'Reply'}
                    </Button>
                    {review.hidden_because ? (
                        <ConfirmButton
                            label="Show on the site"
                            title="Show this review again?"
                            description="Everyone can read it, and it counts in the average."
                            href={`${path}/hiding`}
                            method="delete"
                        />
                    ) : (
                        <Hide path={path} about={about} />
                    )}
                </div>
            )}
        </li>
    );
}

function Reply({ path, review, onClose }: { path: string; review: Review; onClose: () => void }) {
    const form = useForm({ reply: review.reply ?? '' });
    const id = `reply-${review.id}`;

    return (
        <form
            className="grid max-w-prose gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(path, { preserveScroll: true, onSuccess: onClose });
            }}
        >
            <Field
                id={id}
                label="Your reply"
                hint={`Everyone can read it under the review.${review.reply ? ' Leave it empty to remove it.' : ''}`}
                error={form.errors.reply}
            >
                <Textarea
                    id={id}
                    rows={4}
                    maxLength={2000}
                    autoFocus
                    aria-invalid={form.errors.reply ? true : undefined}
                    value={form.data.reply}
                    onChange={(event) => form.setData('reply', event.target.value)}
                />
            </Field>
            <div className="flex gap-2">
                <Button type="submit" disabled={form.processing || (!review.reply && form.data.reply.trim() === '')}>
                    Save reply
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    Cancel
                </Button>
            </div>
        </form>
    );
}

function Hide({ path, about }: { path: string; about: string }) {
    const [isOpen, setIsOpen] = useState(false);
    const form = useForm<{ because: HiddenBecause | '' }>({ because: '' });

    return (
        <AlertDialog open={isOpen} onOpenChange={setIsOpen}>
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline" aria-label={`Take off the site: ${about}`}>
                    Take off the site
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`${path}/hiding`, { preserveScroll: true, onSuccess: () => setIsOpen(false) });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>Take this review off the site?</AlertDialogTitle>
                        <AlertDialogDescription>
                            It stops counting in the average. The reason stays in the audit log.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <fieldset>
                        <legend className="mb-1 text-sm font-medium">Reason</legend>
                        {Object.entries(hiddenReasons).map(([value, label]) => (
                            <RadioChoice
                                key={value}
                                name="because"
                                checked={form.data.because === value}
                                onSelect={() => form.setData('because', value as HiddenBecause)}
                                title={label}
                            />
                        ))}
                        <FieldError message={form.errors.because} />
                    </fieldset>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Keep it</AlertDialogCancel>
                        <Button
                            type="submit"
                            variant="destructive"
                            disabled={form.data.because === '' || form.processing}
                        >
                            Take off the site
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
