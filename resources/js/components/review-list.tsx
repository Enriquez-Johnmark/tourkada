import { Link, usePage } from '@inertiajs/react';
import { Star, Stars } from '@/components/stars';
import { formatMonth, plural } from '@/lib/format';
import type { PublicReview, Score, SharedProps } from '@/types';
import { cn } from 'cn';

interface Props {
    reviews: PublicReview[];
    /** Name the trip of each one, where they are about different trips. */
    withTrip?: boolean;
    className?: string;
}

export function ReviewList({ reviews, withTrip, className }: Props) {
    const { site } = usePage<SharedProps>().props;

    return (
        <ul className={cn('grid divide-y', className)}>
            {reviews.map((review) => (
                <li key={review.id} className="grid gap-4 py-8 first:pt-0 last:pb-0">
                    <Stars rating={review.rating} />
                    {review.body && (
                        <p className="max-w-[60ch] text-xl leading-relaxed break-words whitespace-pre-line text-pretty">
                            {review.body}
                        </p>
                    )}
                    <p className="break-words">
                        <span className="font-semibold">{review.author}</span>
                        <span className="text-muted-foreground">
                            , travelled in {formatMonth(review.travelled_in)}
                            {withTrip && (
                                <>
                                    {' on '}
                                    {review.trip.slug ? (
                                        <Link
                                            href={`/tours/${review.trip.slug}`}
                                            className="rounded-sm text-foreground underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
                                        >
                                            {review.trip.title}
                                        </Link>
                                    ) : (
                                        review.trip.title
                                    )}
                                </>
                            )}
                        </span>
                    </p>
                    {review.reply && (
                        <div className="grid max-w-[60ch] gap-1 rounded-2xl bg-(--brand-tint) px-5 py-4">
                            <p className="font-semibold">Answer from {site.name}</p>
                            <p className="break-words whitespace-pre-line">{review.reply}</p>
                        </div>
                    )}
                </li>
            ))}
        </ul>
    );
}

/** The average, large, with what it is made of. */
export function ScoreSummary({ score, href }: { score: Score; href?: string }) {
    const count = plural(score.count, 'review');

    return (
        <div className="grid content-start gap-3">
            <p className="text-[clamp(4rem,9vw,7rem)] leading-[0.85] font-bold tracking-[-0.05em] tabular-nums">
                {score.average.toFixed(1)}
            </p>
            <Stars rating={score.average} className="h-7 max-w-full" />
            {href ? (
                <Link
                    href={href}
                    className="flex min-h-11 w-fit items-center rounded-sm font-medium underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
                >
                    {score.count === 1 ? 'Read the review' : `Read all ${count}`}
                </Link>
            ) : (
                <p className="text-lg">{count}</p>
            )}
        </div>
    );
}

/** One star and the average, where space is short. */
export function ShortScore({ score }: { score: Score }) {
    return (
        <span className="inline-flex items-center gap-1.5">
            <Star className="size-[1.1em]" />
            <span className="font-semibold tabular-nums">{score.average.toFixed(1)}</span>
            <span className="sr-only">of 5 stars, </span>
            <span className="text-muted-foreground">({plural(score.count, 'review')})</span>
        </span>
    );
}
