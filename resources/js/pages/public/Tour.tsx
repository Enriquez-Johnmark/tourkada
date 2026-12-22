import { Link } from '@inertiajs/react';
import { Check, X } from 'lucide-react';
import { useState } from 'react';
import { Terms } from '@/components/terms';
import { CalendarDay, seatsText } from '@/components/tour-dates';
import { TourPicture } from '@/components/tour-picture';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatMonth, formatPesos, formatTime, plural, rateName } from '@/lib/format';
import type { PackagePhoto, Rate, SaleDate, Terms as TermsShape } from '@/types';

/** How many dates show before someone asks for the rest. */
const FIRST_DATES = 6;

interface Props {
    tour: {
        slug: string;
        title: string;
        summary: string | null;
        itinerary: { title: string; description: string | null }[];
        inclusions: string[];
        exclusions: string[];
        meeting_point: string | null;
        check_in_info: string | null;
        arrival_time: string | null;
        min_pax: number;
        rates: Rate[];
    };
    is_offered: boolean;
    dates: SaleDate[];
    photos: PackagePhoto[];
    can_book: boolean;
    max_guests: number;
    terms: TermsShape;
}

export default function Tour({ tour, is_offered, dates, photos, can_book, max_guests, terms }: Props) {
    const price = tour.rates[0]?.price_centavos ?? 0;
    const days = tour.itinerary.length;

    return (
        <SiteLayout
            header={
                <div className="mx-auto grid max-w-6xl gap-4 px-5 pb-28 pt-6 sm:px-8 sm:pb-36 sm:pt-10">
                    <h1 className="max-w-[18ch] text-[clamp(2.25rem,6.5vw,4.25rem)] font-bold leading-[0.98] tracking-[-0.03em]">
                        {tour.title}
                    </h1>
                    {is_offered ? (
                        <p className="text-lg font-medium">
                            {days > 1 ? `${days} days` : '1 day'}
                            <span aria-hidden="true"> · </span>
                            {formatPesos(price)} per guest
                        </p>
                    ) : (
                        <p role="status" className="max-w-prose text-lg font-medium">
                            We don't offer this trip any more.{' '}
                            <Link href="/" className="underline">
                                See the trips you can book
                            </Link>
                        </p>
                    )}
                </div>
            }
        >
            <div className="mx-auto grid max-w-6xl gap-14 px-5 sm:px-8">
                <Photos photos={photos} title={tour.title} />
                {tour.summary && <p className="max-w-[60ch] text-xl leading-relaxed">{tour.summary}</p>}
                <div className="grid gap-14 lg:grid-cols-[1fr_22rem] lg:gap-16">
                    <div className="grid min-w-0 content-start gap-14">
                        <Itinerary days={tour.itinerary} />
                        <div className="grid gap-10 sm:grid-cols-2">
                            <Things title="Included" items={tour.inclusions} isIncluded />
                            <Things title="Not included" items={tour.exclusions} />
                        </div>
                        <Meeting tour={tour} />
                        <section aria-labelledby="terms" className="grid gap-5">
                            <h2 id="terms" className="text-3xl font-bold tracking-tight">
                                Before you book
                            </h2>
                            <Terms terms={terms} />
                        </section>
                    </div>
                    {is_offered && (
                        <aside
                            aria-labelledby="dates"
                            className="row-start-1 grid content-start gap-8 lg:sticky lg:top-6 lg:col-start-2 lg:self-start"
                        >
                            <Prices rates={tour.rates} />
                            <Dates dates={dates} canBook={can_book} />
                            <p className="text-sm text-muted-foreground">
                                The trip runs with at least {plural(tour.min_pax, 'guest')}. More than {max_guests} of
                                you?{' '}
                                <a href="#contact" className="underline">
                                    Contact us
                                </a>
                                .
                            </p>
                        </aside>
                    )}
                </div>
            </div>
        </SiteLayout>
    );
}

/** One large picture and up to four small ones, pulled up over the edge of the brand color. */
function Photos({ photos, title }: { photos: PackagePhoto[]; title: string }) {
    const [first, ...others] = photos;
    const small = others.slice(0, 4);

    return (
        <div className="relative -mt-20 grid gap-3 sm:-mt-28 md:grid-cols-4">
            <TourPicture
                photo={first}
                title={title}
                sizes={small.length > 0 ? '(min-width: 1152px) 45rem, 92vw' : '(min-width: 1152px) 68rem, 92vw'}
                eager
                className={`aspect-[3/2] rounded-lg ${small.length > 0 ? 'md:col-span-3 md:row-span-4 md:aspect-auto md:h-[30rem]' : 'md:col-span-4 md:aspect-[5/2]'}`}
            />
            {small.length > 0 && (
                <div className="grid grid-cols-2 gap-3 md:row-span-4 md:h-[30rem] md:auto-rows-[minmax(0,1fr)] md:grid-cols-1">
                    {small.map((photo) => (
                        <TourPicture
                            key={photo.id}
                            photo={photo}
                            title={title}
                            sizes="(min-width: 768px) 17rem, 46vw"
                            className="aspect-[3/2] rounded-lg md:aspect-auto md:h-full md:min-h-0"
                        />
                    ))}
                </div>
            )}
        </div>
    );
}

function Itinerary({ days }: { days: Props['tour']['itinerary'] }) {
    return (
        <section aria-labelledby="itinerary" className="grid gap-6">
            <h2 id="itinerary" className="text-3xl font-bold tracking-tight">
                {days.length > 1 ? 'Day by day' : 'The day'}
            </h2>
            <ol className="grid gap-8">
                {days.map((day, index) => (
                    <li key={index} className="grid gap-2 sm:grid-cols-[5rem_1fr] sm:gap-6">
                        {days.length > 1 && (
                            <span className="font-display text-xl font-bold text-primary">Day {index + 1}</span>
                        )}
                        <div className={`grid gap-1.5 ${days.length > 1 ? '' : 'sm:col-span-2'}`}>
                            <h3 className="text-xl font-bold">{day.title}</h3>
                            {day.description && (
                                <p className="max-w-[65ch] whitespace-pre-line leading-relaxed">{day.description}</p>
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
            <ul className="grid gap-2.5">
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

function Meeting({ tour }: { tour: Props['tour'] }) {
    if (!tour.meeting_point && !tour.check_in_info) {
        return null;
    }

    return (
        <section aria-labelledby="meeting" className="grid gap-4">
            <h2 id="meeting" className="text-3xl font-bold tracking-tight">
                Where we meet
            </h2>
            {tour.meeting_point && <p className="text-xl font-medium">{tour.meeting_point}</p>}
            {tour.check_in_info && (
                <p className="max-w-[65ch] whitespace-pre-line leading-relaxed">{tour.check_in_info}</p>
            )}
            {tour.arrival_time && <p>We are back at about {formatTime(tour.arrival_time)}.</p>}
        </section>
    );
}

function Prices({ rates }: { rates: Rate[] }) {
    return (
        <section aria-labelledby="prices" className="grid gap-3">
            <h2 id="prices" className="text-2xl font-bold tracking-tight">
                Price per guest
            </h2>
            <dl className="grid gap-2">
                {rates.map((rate) => (
                    <div key={rate.name ?? ''} className="flex items-baseline justify-between gap-4">
                        <dt>{rateName(rate.name)}</dt>
                        <dd className="font-display text-xl font-bold tabular-nums">
                            {formatPesos(rate.price_centavos)}
                        </dd>
                    </div>
                ))}
            </dl>
            <p className="text-sm text-muted-foreground">In Philippine pesos. This is the full price.</p>
        </section>
    );
}

function Dates({ dates, canBook }: { dates: SaleDate[]; canBook: boolean }) {
    const [isAll, setIsAll] = useState(false);
    const shown = isAll ? dates : dates.slice(0, FIRST_DATES);

    return (
        <section aria-labelledby="dates" className="grid gap-3">
            <h2 id="dates" className="text-2xl font-bold tracking-tight">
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
                            <DateRow date={date} canBook={canBook} />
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

function DateRow({ date, canBook }: { date: SaleDate; canBook: boolean }) {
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
            </span>
        </>
    );

    if (!isOpen || !canBook) {
        return (
            <div
                className={`flex items-center gap-4 rounded-lg border px-3 py-2.5 ${isOpen ? '' : 'border-dashed text-muted-foreground'}`}
            >
                {text}
            </div>
        );
    }

    return (
        <Link
            href={`/book/${date.id}`}
            className="group flex items-center gap-4 rounded-lg border bg-(--brand-tint) px-3 py-2.5 outline-none transition-colors hover:border-primary hover:bg-white focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
            {text}
            <span className="rounded-md bg-primary px-4 py-2 font-medium text-primary-foreground group-hover:bg-(--brand-deep)">
                Book
            </span>
        </Link>
    );
}
