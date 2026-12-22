import { Link, usePage } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { ReviewList, ScoreSummary } from '@/components/review-list';
import { SitePage } from '@/components/site-page';
import type { Paginated, PublicReview, Score, SharedProps } from '@/types';

interface Props {
    reviews: Paginated<PublicReview>;
    /** How many gave 5, 4, 3, 2 and 1 stars. */
    ratings: number[];
    score: Score | null;
    trip: { slug: string; title: string } | null;
}

export default function Reviews({ reviews, ratings, score, trip }: Props) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SitePage
            title={trip ? `Reviews of ${trip.title}` : 'What our guests say'}
            back={trip ? { href: `/tours/${trip.slug}`, label: trip.title } : undefined}
        >
            <div className="mx-auto grid max-w-7xl gap-12 px-5 pt-12 sm:px-8 lg:grid-cols-[20rem_1fr] lg:gap-20">
                {score ? (
                    <>
                        <div className="grid content-start gap-8 lg:sticky lg:top-28 lg:self-start">
                            <ScoreSummary score={score} />
                            <Ratings ratings={ratings} count={score.count} />
                            <p className="max-w-[44ch] text-muted-foreground">
                                Only guests who travelled with {site.name} can write a review. Every rating stays here,
                                good or bad. We only take off a review that is offensive, has private details, isn’t
                                about the trip, or that its writer wants gone.
                            </p>
                            {trip && (
                                <Link
                                    href="/reviews"
                                    className="flex min-h-11 w-fit items-center font-medium underline underline-offset-4"
                                >
                                    Reviews of all trips
                                </Link>
                            )}
                        </div>
                        <div className="grid min-w-0 content-start gap-10">
                            <ReviewList reviews={reviews.data} withTrip={!trip} />
                            <Pagination page={reviews} />
                        </div>
                    </>
                ) : (
                    <div className="grid gap-2 text-lg lg:col-span-2">
                        <p>Nobody has written a review yet.</p>
                        <Link href="/" className="flex min-h-11 w-fit items-center underline underline-offset-4">
                            See the trips you can book
                        </Link>
                    </div>
                )}
            </div>
        </SitePage>
    );
}

function Ratings({ ratings, count }: { ratings: number[]; count: number }) {
    return (
        <dl className="grid gap-2">
            {ratings.map((given, index) => (
                <div key={index} className="grid grid-cols-[4rem_1fr_2.5rem] items-center gap-3 tabular-nums">
                    <dt>
                        {5 - index} {index === 4 ? 'star' : 'stars'}
                    </dt>
                    <dd aria-hidden="true" className="h-2 overflow-hidden rounded-full bg-foreground/10">
                        <span
                            className="block h-full rounded-full bg-foreground"
                            style={{ width: `${(given / count) * 100}%` }}
                        />
                    </dd>
                    <dd className="text-right">{given}</dd>
                </div>
            ))}
        </dl>
    );
}
