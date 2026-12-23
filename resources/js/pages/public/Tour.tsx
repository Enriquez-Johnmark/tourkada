import { Link, usePage } from '@inertiajs/react';
import { Check, Clock, type LucideIcon, MapPin, Users, X } from 'lucide-react';
import { type ReactNode, useEffect, useState } from 'react';
import { Gallery } from '@/components/gallery';
import { ReviewList, ScoreSummary, ShortScore } from '@/components/review-list';
import { BackLink } from '@/components/site-page';
import { Terms } from '@/components/terms';
import { CalendarDay, seatsText } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDay, formatMonth, formatPrice, formatTime, plural, rateName } from '@/lib/format';
import type {
    Extra,
    PackagePhoto,
    PublicReview,
    Rate,
    SaleDate,
    Score,
    SharedProps,
    Terms as TermsShape,
} from '@/types';

/** How many dates show before someone asks for the rest. */
const FIRST_DATES = 6;

interface Props {
    tour: {
        slug: string;
        title: string;
        summary: string | null;
        place: string | null;
        itinerary: { title: string; description: string | null }[];
        inclusions: string[];
        exclusions: string[];
        meeting_point: string | null;
        /** Their names. The times depend on the date. */
        pickup_places: string[];
        check_in_info: string | null;
        arrival_time: string | null;
        min_pax: number;
        rates: Rate[];
        extras: Extra[];
    };
    is_offered: boolean;
    dates: SaleDate[];
    photos: PackagePhoto[];
    score: Score | null;
    reviews: PublicReview[];
    can_book: boolean;
    max_guests: number;
    terms: TermsShape;
}

export default function Tour(props: Props) {
    const { tour, is_offered, dates, photos, score, reviews, can_book, max_guests, terms } = props;
    const days = Math.max(tour.itinerary.length, 1);
    const { site } = usePage<SharedProps>().props;
    const standard = tour.rates[0]?.price_centavos ?? 0;
    const open = dates.filter(({ availability }) => availability === 'open');

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-6 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-8">
                <div className="grid gap-4">
                    <BackLink href="/" label="All trips" />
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
                                {tour.place && ` in ${tour.place}`}
                            </Fact>
                            {tour.meeting_point && <Fact icon={MapPin}>{tour.meeting_point}</Fact>}
                            <Fact icon={Users}>Runs with {plural(tour.min_pax, 'guest')} or more</Fact>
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
                <div className="grid gap-14 pt-4 lg:grid-cols-[1fr_24rem] lg:gap-20 lg:pt-8">
                    <div className="grid min-w-0 content-start gap-14 lg:gap-16">
                        {tour.summary && (
                            <p className="max-w-[38ch] text-2xl leading-snug font-medium tracking-[-0.015em] text-pretty sm:text-3xl">
                                {tour.summary}
                            </p>
                        )}
                        {tour.itinerary.length > 0 && <Itinerary days={tour.itinerary} />}
                        <div className="grid gap-10 sm:grid-cols-2">
                            <Things title="Included" items={tour.inclusions} isIncluded />
                            <Things title="Not included" items={tour.exclusions} />
                        </div>
                        <Meeting tour={tour} />
                        {score && (
                            <section aria-labelledby="reviews" className="grid gap-8">
                                <h2 id="reviews" className={`${sectionTitle} scroll-mt-28`}>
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
                    </div>
                    {is_offered && (
                        <aside
                            aria-labelledby="dates"
                            className="grid content-start gap-6 rounded-3xl border bg-white p-5 shadow-float max-lg:row-start-1 sm:p-6 lg:sticky lg:top-24 lg:self-start"
                        >
                            <Prices rates={tour.rates} extras={tour.extras} />
                            <Dates dates={dates} canBook={can_book} price={standard} />
                            <p className="text-sm text-muted-foreground">
                                {can_book && 'You pay nothing on this site. '}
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
                        </aside>
                    )}
                </div>
            </div>
            {is_offered && open.length > 0 && <DatesBar prices={open.map((date) => date.price_centavos)} />}
        </SiteLayout>
    );
}

const sectionTitle = 'text-[clamp(1.75rem,3.5vw,2.5rem)] leading-tight font-bold tracking-[-0.03em]';

function Fact({ icon: Icon, children }: { icon: LucideIcon; children: ReactNode }) {
    return (
        <li className="flex items-center gap-2">
            <Icon aria-hidden="true" className="size-5 shrink-0 text-primary" />
            <span>{children}</span>
        </li>
    );
}

/** On a phone, the price and the way to the dates stay at hand until the dates are on the screen. */
function DatesBar({ prices }: { prices: number[] }) {
    const lowest = Math.min(...prices);
    const [isNeeded, setIsNeeded] = useState(false);

    useEffect(() => {
        const dates = document.getElementById('dates')?.closest('aside');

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
            className="fixed inset-x-3 bottom-3 z-30 flex items-center justify-between gap-4 rounded-full bg-white py-2 pr-2 pl-6 shadow-float ring-1 ring-foreground/10 lg:hidden"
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

function Itinerary({ days }: { days: Props['tour']['itinerary'] }) {
    return (
        <section aria-labelledby="itinerary" className="grid gap-7">
            <h2 id="itinerary" className={sectionTitle}>
                {days.length > 1 ? 'Day by day' : 'The day'}
            </h2>
            <ol className="grid">
                {days.map((day, index) => (
                    <li key={index} className="group relative flex gap-5 pb-9 last:pb-0 sm:gap-7">
                        {days.length > 1 && (
                            <>
                                <span
                                    aria-hidden="true"
                                    className="absolute top-11 bottom-0 left-[1.3125rem] w-px bg-foreground/20 group-last:hidden"
                                />
                                <span className="grid size-11 shrink-0 place-items-center rounded-full bg-(--brand-tint) text-lg font-bold text-primary">
                                    <span className="sr-only">Day </span>
                                    {index + 1}
                                </span>
                            </>
                        )}
                        <div className={`grid gap-1.5 ${days.length > 1 ? 'pt-2' : ''}`}>
                            <h3 className="text-xl font-bold tracking-tight">{day.title}</h3>
                            {day.description && (
                                <p className="max-w-[60ch] text-lg leading-relaxed whitespace-pre-line text-muted-foreground">
                                    {day.description}
                                </p>
                            )}
                        </div>
                    </li>
                ))}
            </ol>
        </section>
    );
}

function Things({ title, items, isIncluded }: { title: string; items: string[]; isIncluded?: boolean }) {
    if (items.length === 0) {
        return null;
    }

    const Icon = isIncluded ? Check : X;

    return (
        <section className="grid content-start gap-4">
            <h2 className="text-2xl font-bold tracking-tight">{title}</h2>
            <ul className="grid gap-3 text-lg">
                {items.map((item) => (
                    <li key={item} className="flex gap-3">
                        <Icon
                            aria-hidden="true"
                            className={`mt-0.5 size-5 shrink-0 ${isIncluded ? 'text-primary' : 'text-muted-foreground'}`}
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
                <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 rounded-3xl bg-(--brand-tint) p-5 sm:p-6">
                    <p className="flex items-center gap-3 text-xl font-semibold">
                        <MapPin aria-hidden="true" className="size-6 shrink-0 text-primary" />
                        {tour.meeting_point}
                    </p>
                    <Button asChild variant="outline" className="h-11 px-5 text-base">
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

function Prices({ rates, extras }: { rates: Rate[]; extras: Extra[] }) {
    return (
        <section aria-labelledby="prices" className="grid gap-2">
            <h2 id="prices" className="font-semibold">
                Price per guest
            </h2>
            <dl className="grid gap-1">
                {rates.map((rate, index) => (
                    <div key={rate.name ?? ''} className="flex items-baseline justify-between gap-4">
                        <dt>{rateName(rate.name)}</dt>
                        <dd className={`font-bold tracking-tight tabular-nums ${index === 0 ? 'text-3xl' : 'text-xl'}`}>
                            {formatPrice(rate.price_centavos)}
                        </dd>
                    </div>
                ))}
            </dl>
            <p className="text-sm text-muted-foreground">In Philippine pesos. This is the full price.</p>
            {extras.length > 0 && (
                <section aria-labelledby="extras" className="mt-2 grid gap-1 border-t pt-4">
                    <h3 id="extras" className="font-semibold">
                        You can add
                    </h3>
                    <ul className="grid gap-1">
                        {extras.map(({ name, price_centavos, per }) => (
                            <li key={name} className="flex items-baseline justify-between gap-4">
                                <span className="min-w-0 break-words">
                                    {name}
                                    {per === 'booking' && ', for your whole group'}
                                </span>
                                <span className="tabular-nums">{formatPrice(price_centavos)}</span>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </section>
    );
}

function Dates({ dates, canBook, price }: { dates: SaleDate[]; canBook: boolean; price: number }) {
    const [isAll, setIsAll] = useState(false);
    const shown = isAll ? dates : dates.slice(0, FIRST_DATES);

    return (
        <section aria-labelledby="dates" className="grid gap-3 border-t pt-5">
            <h2 id="dates" className="scroll-mt-28 text-2xl font-bold tracking-tight">
                Choose a date
            </h2>
            {dates.length === 0 && (
                <p>
                    No dates are planned yet.{' '}
                    <a href="#contact" className="underline">
                        Ask us when the next trip leaves
                    </a>
                    .
                </p>
            )}
            <ul className="grid gap-2">
                {shown.map((date, index) => {
                    const isNewMonth = date.departs_on.slice(0, 7) !== shown[index - 1]?.departs_on.slice(0, 7);

                    return (
                        <li key={date.id} className="grid gap-2">
                            {isNewMonth && (
                                <p className={`font-medium ${index > 0 ? 'pt-3' : ''}`}>
                                    {formatMonth(date.departs_on)}
                                </p>
                            )}
                            <DateRow date={date} canBook={canBook} price={price} />
                        </li>
                    );
                })}
            </ul>
            {!isAll && dates.length > FIRST_DATES && (
                <Button type="button" variant="outline" className="h-11" onClick={() => setIsAll(true)}>
                    Show {plural(dates.length - FIRST_DATES, 'more date')}
                </Button>
            )}
            {!canBook && dates.length > 0 && (
                <p>
                    <a href="#contact" className="font-medium underline">
                        Contact us to book
                    </a>
                    . We don't take bookings on this site yet.
                </p>
            )}
        </section>
    );
}

/** `price` is the usual one, so a date only names a price that differs. */
function DateRow({ date, canBook, price }: { date: SaleDate; canBook: boolean; price: number }) {
    const isOpen = date.availability === 'open';
    const text = (
        <>
            <span className="w-12 shrink-0">
                <CalendarDay day={date.departs_on} />
            </span>
            <span className="grid min-w-0 flex-1 text-left">
                <span>{formatTime(date.departure_time)}</span>
                <span className={isOpen ? 'font-medium tabular-nums' : ''}>
                    {seatsText(date.availability, date.seats_left)}
                </span>
                {isOpen && date.price_centavos !== price && (
                    <span className="font-bold tabular-nums">{formatPrice(date.price_centavos)} per guest</span>
                )}
            </span>
        </>
    );

    if (!isOpen || !canBook) {
        return (
            <div
                className={`flex items-center gap-4 rounded-2xl border px-3 py-2.5 ${isOpen ? '' : 'border-dashed text-muted-foreground'}`}
            >
                {text}
                {canBook && date.availability === 'full' && (
                    <Button asChild variant="outline" className="h-11 bg-white px-4 text-base text-foreground">
                        <Link href={`/waiting-list/${date.id}`}>
                            Tell me<span className="sr-only"> when seats are free on {formatDay(date.departs_on)}</span>
                        </Link>
                    </Button>
                )}
            </div>
        );
    }

    return (
        <Link
            href={`/book/${date.id}`}
            className="group flex items-center gap-4 rounded-2xl border px-3 py-2.5 outline-none transition-colors hover:border-primary focus-visible:ring-[3px] focus-visible:ring-ring"
        >
            {text}
            <span className="rounded-full bg-primary px-5 py-2 font-semibold transition-colors text-primary-foreground group-hover:bg-(--brand-deep)">
                Book
            </span>
        </Link>
    );
}
