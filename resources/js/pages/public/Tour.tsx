import { Link, usePage } from '@inertiajs/react';
import { BedDouble, CalendarDays, Check, Clock, Globe, MapPin, Plus, Route, Users, Utensils, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { flushSync } from 'react-dom';
import { ActivityMeter, ShortActivity } from '@/components/activity-meter';
import { BoatList } from '@/components/boat-list';
import { BookingCard, type TourDate } from '@/components/booking-card';
import { DateCalendar } from '@/components/date-calendar';
import { DateWish } from '@/components/date-wish';
import { Fact } from '@/components/fact';
import { Gallery } from '@/components/gallery';
import { PrintButton } from '@/components/print-button';
import { PrintedContact, PrintedDates } from '@/components/printed-trip';
import { QuestionList } from '@/components/question-list';
import { ReviewList, ScoreSummary, ShortScore } from '@/components/review-list';
import { hasRoute, loadLand, RouteMap } from '@/components/route-map';
import { type SectionLink, SectionLinks } from '@/components/section-links';
import { ShareButton } from '@/components/share-button';
import { BackLink } from '@/components/site-page';
import { Terms } from '@/components/terms';
import { type Tour as OtherTour, TourCard } from '@/components/tour-card';
import { LocalFees } from '@/components/local-fees';
import { Button } from '@/components/ui/button';
import { Videos } from '@/components/videos';
import { SiteLayout } from '@/layouts/site-layout';
import { type ActivityLevel, describeActivity } from '@/lib/activity';
import { formatPrice, formatShortDay, formatTime, plural, zoneName } from '@/lib/format';
import { countRoute, describeMeals, firstNumbers } from '@/lib/route';
import type {
    BoatCard,
    Extra,
    ItineraryDay,
    LocalFee,
    PackagePhoto,
    PublicReview,
    Question,
    Rate,
    Score,
    SharedProps,
    Terms as TermsShape,
    Video,
} from '@/types';

/** A trip with more days than this shows their titles first. */
const DAYS_IN_FULL = 3;

interface Props {
    tour: {
        slug: string;
        /** The whole address of this page. */
        url: string;
        title: string;
        summary: string | null;
        place: string | null;
        /** The last part of the address of the place's page. */
        place_slug: string | null;
        /** On the site of a company that goes to several countries. */
        country: { name: string; in_words: string; href: string } | null;
        country_code: string;
        /** Whose clock the trip follows. */
        time_zone: string;
        activity_level: ActivityLevel | null;
        highlights: string[];
        good_for: string[];
        not_for: string[];
        videos: Video[];
        itinerary: ItineraryDay[];
        inclusions: string[];
        exclusions: string[];
        meeting_point: string | null;
        /** Their names. The times depend on the date. */
        pickup_places: string[];
        check_in_info: string | null;
        arrival_time: string | null;
        /** While it has no date. */
        expected_when: string | null;
        min_pax: number;
        rates: Rate[];
        extras: Extra[];
        local_fees: LocalFee[];
    };
    is_offered: boolean;
    dates: TourDate[];
    /** Trips to look at next. */
    others: OtherTour[];
    questions: Question[];
    has_more_questions: boolean;
    photos: PackagePhoto[];
    score: Score | null;
    reviews: PublicReview[];
    can_book: boolean;
    max_guests: number;
    terms: TermsShape;
    /** Those that one group can book for this trip. */
    boats: BoatCard[];
}

export default function Tour(props: Props) {
    const { tour, is_offered, dates, others, questions, photos, score, reviews, can_book, max_guests, terms } = props;
    const days = Math.max(tour.itinerary.length, 1);
    const { places, meals, nights } = countRoute(tour.itinerary);
    const { site } = usePage<SharedProps>().props;
    const open = dates.filter(({ availability }) => availability === 'open');
    const [chosen, setChosen] = useState((open[0] ?? dates[0])?.departs_on ?? null);

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-6 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-8">
                <div className="grid gap-4">
                    <div className="flex flex-wrap items-center justify-between gap-3 print:hidden">
                        <BackLink href="/" label="All trips" />
                        {is_offered && (
                            <div className="flex gap-2">
                                <PrintButton label="Print this trip" prepare={() => loadLand(tour.country_code)} />
                                <ShareButton title={tour.title} />
                            </div>
                        )}
                    </div>
                    <h1 className="max-w-[20ch] text-[clamp(2.25rem,5.5vw,4.25rem)] font-bold leading-[1] tracking-[-0.04em]">
                        {tour.title}
                    </h1>
                    {is_offered ? (
                        <ul className="flex flex-wrap gap-x-6 gap-y-2 text-lg" aria-label="In short">
                            {score && (
                                <li>
                                    <a
                                        href="#reviews"
                                        className="rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring"
                                    >
                                        <ShortScore score={score} />
                                    </a>
                                </li>
                            )}
                            <Fact icon={Clock}>
                                {plural(days, 'day')}
                                {nights > 0 && ` and ${plural(nights, 'night')}`}
                                {(tour.place || tour.country) && ' in '}
                                {tour.place_slug ? (
                                    <Link
                                        href={`/places/${tour.place_slug}`}
                                        className="rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
                                    >
                                        {tour.place}
                                    </Link>
                                ) : (
                                    tour.place
                                )}
                                {tour.country && (
                                    <>
                                        {tour.place && ', '}
                                        <Link
                                            href={tour.country.href}
                                            className="rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
                                        >
                                            {tour.place ? tour.country.name : tour.country.in_words}
                                        </Link>
                                    </>
                                )}
                            </Fact>
                            {/* Someone in another time zone would read a time without this as the time there. */}
                            {tour.time_zone !== 'Asia/Manila' && (
                                <Fact icon={Globe}>All times are {zoneName(tour.time_zone)}</Fact>
                            )}
                            {places > 1 && <Fact icon={Route}>{plural(places, 'place')}</Fact>}
                            {tour.activity_level && (
                                <li className="flex">
                                    <ShortActivity level={tour.activity_level} />
                                </li>
                            )}
                            {meals > 0 && <Fact icon={Utensils}>{plural(meals, 'meal')} included</Fact>}
                            {tour.meeting_point && <Fact icon={MapPin}>{tour.meeting_point}</Fact>}
                            <Fact icon={Users}>Runs with {plural(tour.min_pax, 'guest')} or more</Fact>
                            {open[0] && <Fact icon={CalendarDays}>Next trip {formatShortDay(open[0].departs_on)}</Fact>}
                        </ul>
                    ) : (
                        <p role="status" className="max-w-prose text-lg font-medium">
                            We don't offer this trip any more.{' '}
                            <Link href="/" className="underline underline-offset-4">
                                See the trips you can book
                            </Link>
                        </p>
                    )}
                </div>
                <Gallery photos={photos} title={tour.title} trip={tour.slug} />
                <SectionLinks links={sections(props)} />
                <div className="grid gap-x-20 gap-y-14 pt-4 print:block lg:grid-cols-[1fr_24rem] lg:gap-y-16 lg:pt-8">
                    {is_offered && (
                        <section aria-labelledby="dates" className="grid print:hidden min-w-0 content-start gap-5">
                            <h2 id="dates" className={sectionTitle}>
                                {dates.length > 0 ? 'Choose a date' : 'When it leaves'}
                            </h2>
                            {dates.length > 0 && <DateCalendar dates={dates} value={chosen} onChange={setChosen} />}
                            {!dates.some(
                                ({ availability }) => availability === 'open' || availability === 'not_yet',
                            ) && (
                                <DateWish slug={tour.slug} expected={tour.expected_when} hasDates={dates.length > 0} />
                            )}
                        </section>
                    )}
                    {is_offered && (
                        <aside
                            aria-label="Book this trip"
                            className="print:hidden lg:col-start-2 lg:row-span-2 lg:row-start-1"
                        >
                            <div className="grid gap-5 rounded-3xl border bg-white p-5 shadow-float sm:p-6 lg:sticky lg:top-24 lg:tall:top-40">
                                <BookingCard
                                    key={chosen}
                                    rates={tour.rates}
                                    extras={tour.extras}
                                    dates={dates.filter(({ departs_on }) => departs_on === chosen)}
                                    canBook={can_book}
                                    maxGuests={max_guests}
                                />
                                <p className="border-t pt-4 text-sm text-muted-foreground">
                                    {site.has.private_trips ? (
                                        <>
                                            Only your own group, or more than {max_guests} of you?{' '}
                                            <Link
                                                href={`/private-trips?trip=${tour.slug}`}
                                                className="underline underline-offset-4"
                                            >
                                                Ask for a private trip
                                            </Link>
                                            .
                                        </>
                                    ) : (
                                        <>
                                            More than {max_guests} of you?{' '}
                                            <a href="#contact" className="underline underline-offset-4">
                                                Contact us
                                            </a>
                                            .
                                        </>
                                    )}
                                </p>
                            </div>
                        </aside>
                    )}
                    <div className="grid min-w-0 content-start gap-14 print:gap-8 lg:gap-16">
                        {tour.summary && (
                            <p className="max-w-[38ch] text-2xl leading-snug font-medium tracking-[-0.015em] text-pretty sm:text-3xl">
                                {tour.summary}
                            </p>
                        )}
                        {tour.highlights.length > 0 && (
                            <section aria-labelledby="highlights" className="grid gap-5">
                                <h2 id="highlights" className={sectionTitle}>
                                    Highlights
                                </h2>
                                <ul className="grid gap-x-10 text-lg sm:grid-cols-2">
                                    {tour.highlights.map((highlight) => (
                                        <li key={highlight} className="border-t py-4 font-medium text-pretty">
                                            {highlight}
                                        </li>
                                    ))}
                                </ul>
                            </section>
                        )}
                        {tour.videos.length > 0 && (
                            <section aria-labelledby="videos" className="grid gap-5 print:hidden">
                                <h2 id="videos" className={sectionTitle}>
                                    See it for yourself
                                </h2>
                                <Videos videos={tour.videos} photos={photos} trip={tour.title} />
                            </section>
                        )}
                        {is_offered && props.boats.length > 0 && (
                            <section aria-labelledby="boats" className="grid gap-5 print:hidden">
                                <h2 id="boats" className={sectionTitle}>
                                    Have a boat to yourselves
                                </h2>
                                <p className="max-w-prose text-lg">
                                    The same trip for only your group, on a free day you choose.
                                </p>
                                <BoatList boats={props.boats} trip={tour.slug} heading="h3" />
                            </section>
                        )}
                        <Suitability tour={tour} />
                        {tour.itinerary.length > 0 && <Itinerary country={tour.country_code} days={tour.itinerary} />}
                        <div id="included" className={`${linked} grid gap-10 sm:grid-cols-2`}>
                            <Things title="Included" items={tour.inclusions} isGood />
                            <Things title="Not included" items={tour.exclusions} />
                        </div>
                        <LocalFees fees={tour.local_fees} />
                        <Meeting tour={tour} />
                        {is_offered && <PrintedDates dates={dates} extras={tour.extras} />}
                        {score && (
                            <section aria-labelledby="reviews" className="grid print:hidden gap-8">
                                <h2 id="reviews" className={sectionTitle}>
                                    What guests say
                                </h2>
                                <div className="grid gap-10 sm:grid-cols-[auto_1fr] sm:gap-14">
                                    <ScoreSummary
                                        score={score}
                                        href={is_offered ? `/reviews?trip=${tour.slug}` : undefined}
                                    />
                                    {reviews.length > 0 && <ReviewList reviews={reviews} />}
                                </div>
                            </section>
                        )}
                        <section aria-labelledby="terms" className="grid gap-5">
                            <h2 id="terms" className={sectionTitle}>
                                Before you book
                            </h2>
                            <Terms terms={terms} />
                        </section>
                        {is_offered && questions.length > 0 && (
                            <section aria-labelledby="questions" className="grid print:hidden gap-5">
                                <h2 id="questions" className={sectionTitle}>
                                    Common questions
                                </h2>
                                <QuestionList questions={questions} heading="h3" />
                                <Link
                                    href={props.has_more_questions ? '/questions' : '/contact'}
                                    className="flex min-h-11 w-fit items-center font-medium underline underline-offset-4"
                                >
                                    {props.has_more_questions ? 'See all questions' : 'Ask us something else'}
                                </Link>
                            </section>
                        )}
                        <PrintedContact url={tour.url} />
                    </div>
                </div>
                {others.length > 0 && (
                    <section aria-labelledby="others" className="grid print:hidden gap-8 pt-14 lg:pt-20">
                        <h2 id="others" className={sectionTitle}>
                            {is_offered ? 'Other trips you might like' : 'Trips you can book'}
                        </h2>
                        <ul className="grid gap-x-6 gap-y-14 sm:grid-cols-2 lg:grid-cols-3">
                            {others.map((other) => (
                                <TourCard key={other.slug} tour={other} canBook={can_book} />
                            ))}
                        </ul>
                    </section>
                )}
            </div>
            {is_offered && open.length > 0 && <DatesBar prices={open.map((date) => date.price_centavos)} />}
        </SiteLayout>
    );
}

/** What a link leads to stops below the bars that stay at the top. */
const linked = 'scroll-mt-36';
const sectionTitle = `${linked} text-[clamp(1.75rem,3.5vw,2.5rem)] leading-tight font-bold tracking-[-0.03em]`;

/** The parts that this trip's page has, in order. */
function sections({ tour, is_offered, score, questions, boats }: Props): SectionLink[] {
    const suits = tour.good_for.length > 0 || tour.not_for.length > 0;
    const parts: [boolean, string, string][] = [
        [is_offered, 'dates', 'Dates'],
        [tour.highlights.length > 0, 'highlights', 'Highlights'],
        [tour.videos.length > 0, 'videos', tour.videos.length > 1 ? 'Videos' : 'Video'],
        [is_offered && boats.length > 0, 'boats', 'Private boats'],
        [suits, 'suitability', 'Right for you?'],
        [!suits && tour.activity_level !== null, 'activity', 'How active'],
        [tour.itinerary.length > 0, 'itinerary', tour.itinerary.length > 1 ? 'Day by day' : 'The day'],
        [tour.inclusions.length > 0 || tour.exclusions.length > 0, 'included', "What's included"],
        [Boolean(tour.meeting_point || tour.check_in_info), 'meeting', 'Where we meet'],
        [score !== null, 'reviews', 'What guests say'],
        [true, 'terms', 'Before you book'],
        [is_offered && questions.length > 0, 'questions', 'Questions'],
    ];

    return parts.filter(([isThere]) => isThere).map(([, id, label]) => ({ id, label }));
}

/** On a phone, the price and the way to the dates stay at hand until the dates are on the screen. */
function DatesBar({ prices }: { prices: number[] }) {
    const lowest = Math.min(...prices);
    const [isNeeded, setIsNeeded] = useState(false);

    useEffect(() => {
        const dates = document.getElementById('dates')?.closest('section');

        if (!dates) {
            return;
        }

        const observer = new IntersectionObserver(([entry]) => setIsNeeded(entry?.isIntersecting === false));
        observer.observe(dates);

        return () => observer.disconnect();
    }, []);

    return (
        <div
            hidden={!isNeeded}
            className="fixed inset-x-3 bottom-3 z-30 flex items-center justify-between gap-4 rounded-pill bg-white py-2 pr-2 pl-6 shadow-float ring-1 ring-foreground/10 print:hidden lg:hidden"
        >
            <p>
                {prices.some((price) => price !== lowest) && 'From '}
                <span className="text-lg font-bold">{formatPrice(lowest)}</span> per guest
            </p>
            <Button asChild className="h-12 px-6 text-base font-semibold">
                <a href="#dates">Choose a date</a>
            </Button>
        </div>
    );
}

function Itinerary({ country, days }: { country: string; days: ItineraryDay[] }) {
    const isLong = days.length > DAYS_IN_FULL;
    const [open, setOpen] = useState<number[]>([0]);
    const isAllOpen = open.length === days.length;
    const stops = useMemo(() => days.flatMap((day) => day.stops), [days]);
    const numbers = firstNumbers(days);

    // On paper nobody can open a day...
    useEffect(() => {
        const openAll = () => flushSync(() => setOpen(days.map((_, index) => index)));
        window.addEventListener('beforeprint', openAll);

        return () => window.removeEventListener('beforeprint', openAll);
    }, [days]);

    return (
        <section aria-labelledby="itinerary" className="grid gap-7">
            <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
                <h2 id="itinerary" className={sectionTitle}>
                    {days.length > 1 ? 'Day by day' : 'The day'}
                </h2>
                {isLong && (
                    <button
                        type="button"
                        className="min-h-11 rounded-sm font-medium underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring print:hidden"
                        onClick={() => setOpen(isAllOpen ? [] : days.map((_, index) => index))}
                    >
                        {isAllOpen ? 'Close all days' : 'Open all days'}
                    </button>
                )}
            </div>
            {hasRoute(stops) && <RouteMap country={country} stops={stops} isLow={days.length === 1} />}
            <ol className="grid">
                {days.map((day, index) => (
                    <li
                        key={index}
                        className={`group relative flex gap-4 last:pb-0 sm:gap-7 ${isLong ? 'pb-5' : 'pb-9'}`}
                    >
                        {days.length > 1 && (
                            <>
                                <span
                                    aria-hidden="true"
                                    className="absolute top-9 bottom-0 left-8 w-px bg-foreground/20 group-last:hidden"
                                />
                                <span className="mt-1 grid h-8 w-16 shrink-0 place-items-center rounded-pill bg-(--brand-tint) font-bold text-primary">
                                    Day {index + 1}
                                </span>
                            </>
                        )}
                        {isLong && hasDetails(day) ? (
                            <details
                                className="group/day min-w-0 flex-1"
                                open={open.includes(index)}
                                onToggle={(event) => {
                                    const isOpen = event.currentTarget.open;
                                    setOpen((others) => [
                                        ...others.filter((other) => other !== index),
                                        ...(isOpen ? [index] : []),
                                    ]);
                                }}
                            >
                                <summary className="flex min-h-11 cursor-pointer list-none items-center justify-between gap-4 rounded-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring [&::-webkit-details-marker]:hidden">
                                    <h3 className="text-xl font-bold tracking-tight">{day.title}</h3>
                                    <Plus
                                        aria-hidden="true"
                                        className="size-6 shrink-0 transition-transform group-open/day:rotate-45 print:hidden"
                                    />
                                </summary>
                                <DayDetails day={day} firstNumber={numbers[index]} />
                            </details>
                        ) : (
                            <div className={`grid gap-1.5 ${days.length > 1 ? 'pt-1.5' : ''}`}>
                                <h3 className="text-xl font-bold tracking-tight">{day.title}</h3>
                                <DayDetails day={day} firstNumber={numbers[index]} />
                            </div>
                        )}
                    </li>
                ))}
            </ol>
        </section>
    );
}

const hasDetails = ({ description, stops, meals, stay }: ItineraryDay) =>
    Boolean(description || stay) || stops.length > 0 || meals.length > 0;

function DayDetails({ day, firstNumber = 1 }: { day: ItineraryDay; firstNumber?: number }) {
    if (!hasDetails(day)) {
        return null;
    }

    return (
        <div className="grid gap-4 pt-1.5">
            {day.stops.length > 0 && (
                <ul className="flex flex-wrap gap-x-5 gap-y-2" aria-label="Stops">
                    {day.stops.map(({ name }, index) => (
                        <li key={index} className="flex items-center gap-2 font-medium">
                            <span className="grid h-6 min-w-6 place-items-center rounded-full bg-primary px-1.5 text-sm leading-none font-bold text-white tabular-nums [print-color-adjust:exact]">
                                {firstNumber + index}
                            </span>
                            {name}
                        </li>
                    ))}
                </ul>
            )}
            {day.description && (
                <p className="max-w-[60ch] text-lg leading-relaxed whitespace-pre-line text-muted-foreground">
                    {day.description}
                </p>
            )}
            {(day.meals.length > 0 || day.stay) && (
                <ul className="flex flex-wrap gap-x-6 gap-y-2">
                    {day.meals.length > 0 && <Fact icon={Utensils}>{describeMeals(day.meals)} included</Fact>}
                    {day.stay && <Fact icon={BedDouble}>Sleep: {day.stay}</Fact>}
                </ul>
            )}
        </div>
    );
}

/** Helps someone see before they book whether the trip suits them. */
function Suitability({ tour }: { tour: Props['tour'] }) {
    const hasLists = tour.good_for.length > 0 || tour.not_for.length > 0;
    const activity = tour.activity_level && <Activity level={tour.activity_level} heading={hasLists ? 'h3' : 'h2'} />;

    if (!hasLists) {
        return activity;
    }

    return (
        <section aria-labelledby="suitability" className="grid gap-7">
            <h2 id="suitability" className={sectionTitle}>
                Is this trip right for you?
            </h2>
            <div className="grid gap-10 sm:grid-cols-2">
                <Things title="Good for" items={tour.good_for} heading="h3" isGood />
                <Things title="Not for" items={tour.not_for} heading="h3" />
            </div>
            {activity}
            <p className="text-lg print:hidden">
                Not sure?{' '}
                <Link href="/contact" className="underline underline-offset-4">
                    Ask us before you book
                </Link>
                .
            </p>
        </section>
    );
}

function Activity({ level, heading: Heading }: { level: ActivityLevel; heading: 'h2' | 'h3' }) {
    const { name, description, step } = describeActivity(level);

    return (
        <section
            aria-labelledby="activity"
            className="flex flex-wrap items-center gap-x-7 gap-y-4 rounded-3xl bg-(--brand-panel) p-5 sm:flex-nowrap sm:p-6"
        >
            <ActivityMeter level={level} className="h-12" />
            <div className="grid gap-1">
                <Heading id="activity" className="scroll-mt-40 text-xl font-bold tracking-tight">
                    How active it is: {name.toLowerCase()}, {step} of 5
                </Heading>
                <p className="max-w-[52ch] text-lg text-pretty">{description}</p>
            </div>
        </section>
    );
}

interface ThingsProps {
    title: string;
    items: string[];
    heading?: 'h2' | 'h3';
    isGood?: boolean;
}

function Things({ title, items, heading: Heading = 'h2', isGood }: ThingsProps) {
    if (items.length === 0) {
        return null;
    }

    const Icon = isGood ? Check : X;

    return (
        <section className="grid content-start gap-4">
            <Heading className="text-2xl font-bold tracking-tight">{title}</Heading>
            <ul className="grid gap-3 text-lg">
                {items.map((item) => (
                    <li key={item} className="flex gap-3">
                        <Icon
                            aria-hidden="true"
                            className={`mt-0.5 size-5 shrink-0 ${isGood ? 'text-primary' : 'text-muted-foreground'}`}
                        />
                        {item}
                    </li>
                ))}
            </ul>
        </section>
    );
}

const listed = (names: string[]) => new Intl.ListFormat('en', { type: 'disjunction' }).format(names);

function Meeting({ tour }: { tour: Props['tour'] }) {
    if (!tour.meeting_point && !tour.check_in_info) {
        return null;
    }

    return (
        <section aria-labelledby="meeting" className="grid gap-4">
            <h2 id="meeting" className={sectionTitle}>
                Where we meet
            </h2>
            {tour.meeting_point && (
                <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 rounded-3xl bg-(--brand-panel) p-5 sm:p-6">
                    <p className="flex items-center gap-3 text-xl font-semibold">
                        <MapPin aria-hidden="true" className="size-6 shrink-0 text-primary" />
                        {tour.meeting_point}
                    </p>
                    <Button asChild variant="outline" className="h-11 px-5 text-base print:hidden">
                        <a
                            href={`https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(tour.meeting_point)}`}
                            rel="noreferrer"
                        >
                            Open in Google Maps
                        </a>
                    </Button>
                </div>
            )}
            {tour.pickup_places.length > 0 && (
                <p className="max-w-[65ch] leading-relaxed">
                    We can also pick you up at {listed(tour.pickup_places)}. Choose the place when you book, and see
                    what time we come.
                </p>
            )}
            {tour.check_in_info && (
                <p className="max-w-[65ch] whitespace-pre-line leading-relaxed">{tour.check_in_info}</p>
            )}
            {tour.arrival_time && <p>We are back at about {formatTime(tour.arrival_time)}.</p>}
        </section>
    );
}
