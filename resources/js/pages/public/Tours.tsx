import { Link, usePage } from '@inertiajs/react';
import { type Kind, KindList } from '@/components/kind-list';
import { type Place, PlaceList } from '@/components/place-list';
import { PostList } from '@/components/post-list';
import { ReviewList, ScoreSummary } from '@/components/review-list';
import { type FirstPage, SiteHero } from '@/components/site-hero';
import { type Tour, TourList } from '@/components/tour-card';
import { toQuery, type TripChoices, type TripFilter, TripFilters } from '@/components/trip-filters';
import { type WeekDay, WeekStrip } from '@/components/week-strip';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDay, plural } from '@/lib/format';
import { photoSources } from '@/lib/pictures';
import type { PostSummary, PublicReview, Score, SharedProps } from '@/types';

interface Props {
    first_page: FirstPage;
    tours: Tour[];
    /** Those that nobody can book yet. */
    planned: Tour[];
    /** Seven days, with the chosen one in the middle where possible. Empty when there are no trips at all. */
    week: WeekDay[];
    /** Empty when there is only one. */
    places: Place[];
    posts: PostSummary[];
    reviews: PublicReview[];
    score: Score | null;
    filters: TripFilter;
    choices: TripChoices;
    /** Empty when there is only one. */
    kinds: Kind[];
    today: string;
    can_book: boolean;
}

export default function Tours({
    first_page,
    tours,
    week,
    places,
    posts,
    reviews,
    score,
    planned,
    filters,
    choices,
    kinds,
    today,
    can_book,
}: Props) {
    const photo = first_page.photo && { ...photoSources(first_page.photo), alt: first_page.photo.description };
    const isFiltered = Object.keys(toQuery(filters)).length > 0;

    return (
        <SiteLayout>
            <SiteHero words={first_page} photo={photo} tours={tours} filters={filters} today={today} />
            <div className="mx-auto grid max-w-7xl gap-24 px-5 pt-16 sm:px-8 lg:gap-32 lg:pt-24">
                <section aria-labelledby="tours" className="grid scroll-mt-24 gap-8 lg:gap-10">
                    <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
                        <h2
                            id="tours"
                            className="scroll-mt-28 text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                            aria-live="polite"
                        >
                            {heading(tours.length, filters)}
                        </h2>
                        {isFiltered && (
                            <Link
                                href="/"
                                preserveScroll
                                className="flex min-h-11 items-center font-medium underline underline-offset-4"
                            >
                                Show all trips
                            </Link>
                        )}
                    </div>
                    <TripFilters filters={filters} choices={choices} />
                    {week.length > 0 && <WeekStrip week={week} filters={filters} today={today} />}
                    {tours.length === 0 ? (
                        <NothingFound isFiltered={isFiltered} />
                    ) : (
                        <TourList tours={tours} canBook={can_book} guests={filters.guests} />
                    )}
                </section>
                {planned.length > 0 && (
                    <section aria-labelledby="planned" className="grid gap-8 lg:gap-10">
                        <h2
                            id="planned"
                            className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                        >
                            Coming later
                        </h2>
                        <TourList tours={planned} canBook={can_book} />
                    </section>
                )}
                {kinds.length > 0 && (
                    <section aria-labelledby="kinds" className="grid gap-8 lg:gap-10">
                        <h2
                            id="kinds"
                            className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                        >
                            Choose what you like
                        </h2>
                        <KindList kinds={kinds} filters={filters} />
                    </section>
                )}
                {places.length > 0 && (
                    <section aria-labelledby="places" className="grid gap-8 lg:gap-10">
                        <h2
                            id="places"
                            className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                        >
                            Where we go
                        </h2>
                        <PlaceList places={places} />
                    </section>
                )}
                {can_book && <HowItWorks />}
                {score && reviews.length > 0 && (
                    <section
                        aria-labelledby="reviews"
                        className="grid gap-10 lg:grid-cols-[1fr_2fr] lg:gap-x-20 lg:gap-y-12"
                    >
                        <div className="grid content-start gap-8">
                            <h2
                                id="reviews"
                                className="max-w-[12ch] text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                            >
                                What our guests say
                            </h2>
                            <ScoreSummary score={score} href="/reviews" />
                        </div>
                        <ReviewList reviews={reviews} withTrip />
                    </section>
                )}
                {posts.length > 0 && (
                    <section aria-labelledby="posts" className="grid gap-8 lg:gap-10">
                        <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
                            <h2
                                id="posts"
                                className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]"
                            >
                                Before you travel
                            </h2>
                            <Link
                                href="/blog"
                                className="flex min-h-11 items-center font-medium underline underline-offset-4"
                            >
                                Read the blog
                            </Link>
                        </div>
                        <PostList posts={posts} heading="h3" />
                    </section>
                )}
            </div>
        </SiteLayout>
    );
}

function heading(count: number, { date, guests }: TripFilter): string {
    if (count === 0) {
        return 'No trips found';
    }

    const who = guests > 1 ? ` for ${plural(guests, 'guest')}` : '';

    return date
        ? `${plural(count, 'trip')}${who} from ${formatDay(date)}`
        : `${plural(count, 'trip')} you can book${who}`;
}

/** What happens, for a company that shows how to pay and for one that writes about it later. */
const steps = (showsPayment: boolean) => [
    ['Choose a date', 'Every date shows how many seats are left.'],
    [
        'Send your booking',
        `Tell us who is coming. You need no account${showsPayment ? '.' : ', and you pay nothing on this site.'}`,
    ],
    showsPayment
        ? ['Pay to keep your seats', 'We hold your seats meanwhile, and confirm your booking by email.']
        : ['We confirm by email', 'We hold your seats, check your booking and write to you with how to pay.'],
];

function HowItWorks() {
    const { site } = usePage<SharedProps>().props;

    return (
        <section
            aria-labelledby="how"
            className="grid gap-10 rounded-4xl bg-(--brand-panel) p-6 sm:p-10 lg:grid-cols-[2fr_3fr] lg:gap-16 lg:p-14"
        >
            <h2 id="how" className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-[1.05] tracking-[-0.03em]">
                How booking works
            </h2>
            <ol className="grid divide-y">
                {steps(site.has.payments).map(([title, text], index) => (
                    <li key={title} className="flex gap-6 py-6 first:pt-0 last:pb-0">
                        <span aria-hidden="true" className="w-8 shrink-0 font-display text-3xl font-bold text-primary">
                            {index + 1}
                        </span>
                        <div className="grid gap-1">
                            <h3 className="text-xl font-bold tracking-tight">{title}</h3>
                            <p className="max-w-[48ch] text-muted-foreground">{text}</p>
                        </div>
                    </li>
                ))}
            </ol>
        </section>
    );
}

function NothingFound({ isFiltered }: { isFiltered: boolean }) {
    return (
        <div className="grid max-w-prose gap-2 text-lg">
            {isFiltered ? (
                <p>
                    No trip fits all of that. Try an earlier day, fewer guests or another place, or ask us about your
                    group.
                </p>
            ) : (
                <p>There are no open dates right now. Contact us and we'll tell you when the next trips leave.</p>
            )}
            <a
                href="#contact"
                className="flex min-h-11 w-fit items-center font-medium text-primary underline underline-offset-4"
            >
                Contact us
            </a>
        </div>
    );
}
