import { Link, useForm, usePage } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { useState } from 'react';
import { CountInput } from '@/components/count-input';
import { IslandChart } from '@/components/island-chart';
import { PostList } from '@/components/post-list';
import { ReviewList, ScoreSummary, ShortScore } from '@/components/review-list';
import { TourPicture } from '@/components/tour-picture';
import { toQuery, type TripChoices, type TripFilter, TripFilters } from '@/components/trip-filters';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDay, formatPrice, formatShortDay, formatTime, plural } from '@/lib/format';
import { photoSources } from '@/lib/pictures';
import { cn } from 'cn';
import type { PackagePhoto, PostSummary, PublicReview, Score, SharedProps, TripDate } from '@/types';

interface Tour {
    slug: string;
    title: string;
    summary: string | null;
    score: Score | null;
    days: number;
    place: string | null;
    /** The lowest one of the dates that take bookings. */
    price_centavos: number;
    has_other_prices: boolean;
    photo: PackagePhoto | null;
    dates: (TripDate & { seats_left: number })[];
    more_dates: number;
}

interface Props {
    tours: Tour[];
    posts: PostSummary[];
    reviews: PublicReview[];
    score: Score | null;
    filters: TripFilter;
    choices: TripChoices;
    today: string;
    can_book: boolean;
}

export default function Tours({ tours, posts, reviews, score, filters, choices, today, can_book }: Props) {
    const isFiltered = Object.keys(toQuery(filters)).length > 0;

    return (
        <SiteLayout>
            <Hero tours={tours} filters={filters} today={today} />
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
                    {tours.length === 0 ? (
                        <NothingFound isFiltered={isFiltered} />
                    ) : (
                        <ul
                            className={cn(
                                'grid gap-x-6 gap-y-14',
                                tours.length > 1 && 'sm:grid-cols-2',
                                tours.length > 2 && 'lg:grid-cols-3',
                            )}
                        >
                            {tours.map((tour) => (
                                <TourCard key={tour.slug} tour={tour} canBook={can_book} isAlone={tours.length === 1} />
                            ))}
                        </ul>
                    )}
                </section>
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

/** The photo of the trip that leaves next. Pointing at another trip beside it shows that one instead. */
function Hero({ tours, filters, today }: Pick<Props, 'tours' | 'filters' | 'today'>) {
    const { site } = usePage<SharedProps>().props;
    const next = tours.filter((tour) => tour.photo).slice(0, 3);
    const [shown, setShown] = useState<string>();
    // The photo fills the height, so on a phone it is wider than the screen. `public::tours::index` asks for the same.
    const sizes = '(min-width: 1024px) 100vw, 130vw';
    const current = next.find((tour) => tour.slug === shown) ?? next[0];

    return (
        <div className="px-3 sm:px-4">
            <div className="relative isolate flex min-h-[min(44rem,calc(100svh-6rem))] flex-col justify-end overflow-hidden rounded-[2rem] bg-primary text-white">
                <div className="settle absolute inset-0 -z-20">
                    {next.length === 0 && <IslandChart seed={site.name} />}
                    {next.map(
                        ({ slug, photo }, index) =>
                            photo && (
                                <img
                                    key={slug}
                                    {...photoSources(photo)}
                                    sizes={sizes}
                                    alt=""
                                    loading={index === 0 ? 'eager' : 'lazy'}
                                    fetchPriority={index === 0 ? 'high' : 'low'}
                                    className={cn(
                                        'absolute inset-0 size-full object-cover transition-opacity duration-700',
                                        index > 0 && 'hidden lg:block',
                                        slug !== current?.slug && 'opacity-0',
                                    )}
                                />
                            ),
                    )}
                </div>
                {/* White text has to read well even on a photo of white sand... */}
                <div className="absolute inset-0 -z-10 bg-linear-to-t from-black/75 via-black/58 via-50% to-transparent" />
                <div className="mx-auto grid w-full max-w-7xl gap-10 p-5 pt-40 sm:p-8 lg:grid-cols-[1fr_auto] lg:items-end lg:pb-12">
                    <div className="grid gap-7">
                        <div className="grid gap-4">
                            <h1 className="max-w-[11ch] text-[clamp(3rem,8vw,6rem)] font-bold leading-[0.94] tracking-[-0.04em]">
                                When do you want to go?
                            </h1>
                            <p className="max-w-[44ch] text-lg sm:text-xl">
                                Choose a day and how many you are. See which {site.name} trips still have seats for
                                everyone.
                            </p>
                        </div>
                        <Finder filters={filters} today={today} />
                    </div>
                    {next.length > 1 && (
                        <section aria-labelledby="next" className="hidden w-88 gap-3 lg:grid">
                            <h2 id="next" className="px-3 font-semibold">
                                Leaving next
                            </h2>
                            <ul className="grid gap-1">
                                {next.map((tour) => (
                                    <li key={tour.slug}>
                                        <NextTrip
                                            tour={tour}
                                            isShown={tour.slug === current?.slug}
                                            onPoint={() => setShown(tour.slug)}
                                        />
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                </div>
            </div>
        </div>
    );
}

function NextTrip({ tour, isShown, onPoint }: { tour: Tour; isShown: boolean; onPoint: () => void }) {
    const [date] = tour.dates;

    return (
        <Link
            href={`/tours/${tour.slug}`}
            onMouseEnter={onPoint}
            onFocus={onPoint}
            className={cn(
                'flex items-center gap-4 rounded-2xl p-3 outline-none transition-colors focus-visible:ring-[3px] focus-visible:ring-white',
                isShown ? 'bg-white text-foreground' : 'text-white',
            )}
        >
            <TourPicture photo={tour.photo} title={tour.title} sizes="4rem" className="size-14 shrink-0 rounded-xl" />
            <span className="grid min-w-0">
                <span className="truncate font-semibold">{tour.title}</span>
                {date && (
                    <span className="text-sm tabular-nums">
                        {formatShortDay(date.departs_on)}, {plural(date.seats_left, 'seat')} left
                    </span>
                )}
            </span>
        </Link>
    );
}

function Finder({ filters, today }: Pick<Props, 'filters' | 'today'>) {
    const form = useForm({ date: filters.date ?? '', guests: filters.guests });

    return (
        <form
            className="grid max-w-2xl gap-2 rounded-[1.75rem] bg-white p-2 text-foreground shadow-float sm:grid-cols-[1fr_auto_auto] sm:items-center sm:rounded-full"
            onSubmit={(event) => {
                event.preventDefault();
                form.transform(({ date, guests }) => toQuery({ ...filters, date: date || null, guests }));
                form.get('/', {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: () => document.getElementById('tours')?.scrollIntoView(),
                });
            }}
        >
            <div className="relative grid rounded-[1.375rem] px-5 py-2 transition-shadow focus-within:ring-[3px] focus-within:ring-ring sm:rounded-full sm:px-6">
                <label htmlFor="date" className="text-sm font-semibold">
                    Leaving on or after
                </label>
                <input
                    id="date"
                    type="date"
                    min={today}
                    data-empty={form.data.date === '' ? '' : undefined}
                    className="peer h-7 w-full bg-transparent text-base outline-none"
                    value={form.data.date}
                    onChange={(event) => form.setData('date', event.target.value)}
                />
                {form.data.date === '' && (
                    <span
                        aria-hidden="true"
                        className="any-day pointer-events-none absolute bottom-2.5 left-5 sm:left-6"
                    >
                        Any day
                    </span>
                )}
            </div>
            <div className="flex items-center justify-between gap-4 border-t px-5 py-2 sm:border-t-0 sm:border-l sm:py-1 sm:pr-3">
                <label htmlFor="guests" className="text-sm font-semibold">
                    Guests
                </label>
                <CountInput
                    id="guests"
                    name="guests"
                    value={form.data.guests}
                    onChange={(guests) => form.setData('guests', guests)}
                />
            </div>
            <Button
                type="submit"
                className="h-14 px-7 text-base has-[>svg]:px-7 font-semibold"
                disabled={form.processing}
            >
                <Search aria-hidden="true" className="size-5" />
                See trips
            </Button>
        </form>
    );
}

function TourCard({ tour, canBook, isAlone }: { tour: Tour; canBook: boolean; isAlone: boolean }) {
    const page = `/tours/${tour.slug}`;

    return (
        <li
            className={cn(
                'group relative grid content-start gap-5',
                isAlone && 'md:grid-cols-[3fr_2fr] md:items-center md:gap-12',
            )}
        >
            <div className="relative">
                <TourPicture
                    photo={tour.photo}
                    title={tour.title}
                    trip={tour.slug}
                    sizes={
                        isAlone
                            ? '(min-width: 768px) 58vw, 92vw'
                            : '(min-width: 1024px) 40rem, (min-width: 640px) 80vw, 92vw'
                    }
                    className={cn(
                        'rounded-3xl *:transition-transform *:duration-700 *:ease-out group-hover:*:scale-[1.04]',
                        isAlone ? 'aspect-[3/2]' : 'aspect-[4/3] sm:aspect-[4/5]',
                    )}
                />
                <span className="absolute top-4 left-4 rounded-full bg-white px-3.5 py-1.5 text-sm font-semibold">
                    {plural(Math.max(tour.days, 1), 'day')}
                    {tour.place && ` in ${tour.place}`}
                </span>
            </div>
            <div className="grid content-start gap-4">
                <div className="grid gap-1.5">
                    <h3 className="text-2xl font-bold leading-tight tracking-[-0.02em]">
                        {/* The whole card opens the trip, except for its dates. */}
                        <Link
                            href={page}
                            viewTransition
                            className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring focus-visible:after:ring-offset-4"
                        >
                            {tour.title}
                        </Link>
                    </h3>
                    {tour.summary && <p className="line-clamp-2 text-muted-foreground">{tour.summary}</p>}
                    <p className="pt-1">
                        {tour.has_other_prices && 'From '}
                        <span className="text-lg font-bold">{formatPrice(tour.price_centavos)}</span> per guest
                    </p>
                    {tour.score && (
                        <p>
                            <ShortScore score={tour.score} />
                        </p>
                    )}
                </div>
                <ul className="flex flex-wrap gap-2" aria-label={`Dates of ${tour.title}`}>
                    {tour.dates.map((date) => (
                        <li key={date.id}>
                            <Link
                                href={canBook ? `/book/${date.id}` : page}
                                className="relative flex min-h-11 items-center gap-2 rounded-full border px-4 text-[0.9375rem] outline-none transition-colors hover:border-primary hover:bg-primary hover:text-primary-foreground focus-visible:ring-[3px] focus-visible:ring-ring"
                            >
                                <span className="font-semibold">{formatShortDay(date.departs_on)}</span>
                                <span className="sr-only">at {formatTime(date.departure_time)}</span>
                                <span className="tabular-nums">
                                    {date.seats_left}
                                    <span className="sr-only"> seats</span> left
                                </span>
                            </Link>
                        </li>
                    ))}
                    {tour.more_dates > 0 && (
                        <li className="flex min-h-11 items-center text-[0.9375rem]">
                            and {plural(tour.more_dates, 'more date')}
                        </li>
                    )}
                </ul>
            </div>
        </li>
    );
}

const steps = [
    ['Choose a date', 'Every date shows how many seats are left.'],
    ['Send your booking', 'Tell us who is coming. You need no account, and you pay nothing on this site.'],
    ['We confirm by email', 'We hold your seats, check your booking and write to you with how to pay.'],
];

function HowItWorks() {
    return (
        <section
            aria-labelledby="how"
            className="grid gap-10 rounded-[2rem] bg-(--brand-tint) p-6 sm:p-10 lg:grid-cols-[2fr_3fr] lg:gap-16 lg:p-14"
        >
            <h2 id="how" className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-[1.05] tracking-[-0.03em]">
                How booking works
            </h2>
            <ol className="grid divide-y">
                {steps.map(([title, text], index) => (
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
