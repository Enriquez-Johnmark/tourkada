import { Link } from '@inertiajs/react';
import { CalendarDays, Map as MapIcon, Tag } from 'lucide-react';
import type { ReactNode } from 'react';
import { Fact } from '@/components/fact';
import { Gallery } from '@/components/gallery';
import { type Place as OtherPlace, PlaceList } from '@/components/place-list';
import { PostList } from '@/components/post-list';
import { PostText } from '@/components/post-text';
import { ReviewList, ScoreSummary, ShortScore } from '@/components/review-list';
import { ShareButton } from '@/components/share-button';
import { BackLink } from '@/components/site-page';
import { type Tour, TourList } from '@/components/tour-card';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice, formatShortDay, plural } from '@/lib/format';
import type { PackagePhoto, PostSummary, PublicReview, Score } from '@/types';

interface Props {
    /** `in_words` is the name inside a sentence, such as "the Philippines". */
    place: { name: string; in_words: string; slug: string };
    /** The country of a place, on the site of a company that goes to several. */
    country: { name: string; in_words: string; href: string } | null;
    /** What the first page has to choose to show the same trips. */
    filter: Record<string, string>;
    /** What the company says about it, in Markdown. */
    text: string | null;
    /** Those with open dates come first. */
    tours: Tour[];
    /** Beside the main photo of each trip, which its card shows. */
    photos: PackagePhoto[];
    score: Score | null;
    reviews: PublicReview[];
    posts: PostSummary[];
    /** The places of a country. Empty for a place. */
    inside: OtherPlace[];
    others: OtherPlace[];
    can_book: boolean;
}

export default function Place({
    place,
    country,
    filter,
    text,
    tours,
    photos,
    score,
    reviews,
    posts,
    inside,
    others,
    can_book,
}: Props) {
    const open = tours.filter(({ dates }) => dates.length > 0);
    const lowest = Math.min(...open.map((tour) => tour.price_centavos));
    const isFrom = open.some((tour) => tour.has_other_prices || tour.price_centavos !== lowest);
    const next = open.map(({ dates }) => dates[0]?.departs_on ?? '').toSorted()[0];

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-6 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-8">
                <div className="grid gap-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <BackLink
                            href={country?.href ?? '/'}
                            label={country ? `All of ${country.in_words}` : 'All trips'}
                        />
                        <ShareButton title={`Trips in ${place.in_words}`} label="Share this place" />
                    </div>
                    <h1 className="font-place max-w-[20ch] text-[clamp(2.75rem,8vw,6rem)] font-bold leading-[0.98] tracking-[-0.04em] break-words">
                        {place.name}
                    </h1>
                    <ul className="flex flex-wrap gap-x-6 gap-y-2 text-lg" aria-label="In short">
                        {score && (
                            <li>
                                <ShortScore score={score} />
                            </li>
                        )}
                        <Fact icon={MapIcon}>{plural(tours.length, 'trip')}</Fact>
                        {next && (
                            <>
                                <Fact icon={Tag}>
                                    {isFrom && 'From '}
                                    {formatPrice(lowest)} per guest
                                </Fact>
                                <Fact icon={CalendarDays}>Next trip {formatShortDay(next)}</Fact>
                            </>
                        )}
                    </ul>
                </div>
                {photos.length > 0 && <Gallery photos={photos} title={place.name} trip={`in-${place.slug}`} />}
                {text && (
                    <div className="pt-4 text-lg lg:pt-8 lg:text-xl">
                        <PostText text={text} />
                    </div>
                )}
                <div className="grid gap-24 pt-8 lg:gap-32 lg:pt-12">
                    {inside.length > 1 && (
                        <Part id="places" title={`Places in ${place.in_words}`}>
                            <PlaceList places={inside} />
                        </Part>
                    )}
                    <Part
                        id="trips"
                        title={`Trips in ${place.in_words}`}
                        more={
                            open.length > 0 && (
                                <MoreLink href={`/?${new URLSearchParams(filter)}#tours`}>
                                    Choose by date and guests
                                </MoreLink>
                            )
                        }
                    >
                        <TourList tours={tours} canBook={can_book} />
                    </Part>
                    {score && reviews.length > 0 && (
                        <section
                            aria-labelledby="reviews"
                            className="grid gap-10 lg:grid-cols-[1fr_2fr] lg:gap-x-20 lg:gap-y-12"
                        >
                            <div className="grid content-start gap-8">
                                <h2 id="reviews" className={`max-w-[14ch] ${title}`}>
                                    What guests say about these trips
                                </h2>
                                <ScoreSummary score={score} />
                            </div>
                            <ReviewList reviews={reviews} withTrip />
                        </section>
                    )}
                    {posts.length > 0 && (
                        <Part
                            id="posts"
                            title={`Read about ${place.name}`}
                            more={<MoreLink href="/blog">Read the blog</MoreLink>}
                        >
                            <PostList posts={posts} heading="h3" />
                        </Part>
                    )}
                    {others.length > 0 && (
                        <Part id="others" title={country ? `More of ${country.in_words}` : 'Other places we go'}>
                            <PlaceList places={others} />
                        </Part>
                    )}
                </div>
            </div>
        </SiteLayout>
    );
}

const title = 'text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]';

function Part({
    id,
    title: text,
    more,
    children,
}: {
    id: string;
    title: string;
    more?: ReactNode;
    children: ReactNode;
}) {
    return (
        <section aria-labelledby={id} className="grid gap-8 lg:gap-10">
            <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
                <h2 id={id} className={title}>
                    {text}
                </h2>
                {more}
            </div>
            {children}
        </section>
    );
}

function MoreLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="flex min-h-11 items-center rounded-sm font-medium underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
        >
            {children}
        </Link>
    );
}
