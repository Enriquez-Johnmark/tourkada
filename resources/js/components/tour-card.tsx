import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import { ShortActivity } from '@/components/activity-meter';
import { GuidePrice } from '@/components/guide-price';
import { ShortScore } from '@/components/review-list';
import { bookPath } from '@/components/tour-dates';
import { TourPicture } from '@/components/tour-picture';
import { formatPrice, formatShortDay, formatTime, plural } from '@/lib/format';
import type { ActivityLevel } from '@/lib/activity';
import type { PackagePhoto, Score, TripDate } from '@/types';

export interface Tour {
    slug: string;
    title: string;
    summary: string | null;
    score: Score | null;
    days: number;
    activity_level: ActivityLevel | null;
    place: string | null;
    /** Its name, on the site of a company that goes to several countries. */
    country: string | null;
    /** The lowest one of the dates that take bookings. */
    price_centavos: number;
    has_other_prices: boolean;
    photo: PackagePhoto | null;
    dates: (TripDate & { id: number; seats_left: number })[];
    more_dates: number;
    /** When it will run, in the company's own words, while it has no date. */
    expected_when: string | null;
    /** When booking opens, while no date takes bookings yet. */
    opens_on: string | null;
}

interface Props {
    tour: Tour;
    canBook: boolean;
    guests?: number;
    /** The only one in its list, so it may take the whole width. */
    isAlone?: boolean;
}

interface ListProps {
    tours: Tour[];
    canBook: boolean;
    guests?: number;
}

export function TourList({ tours, canBook, guests }: ListProps) {
    return (
        <ul
            className={cn(
                'grid gap-x-6 gap-y-14',
                tours.length > 1 && 'sm:grid-cols-2',
                tours.length > 2 && 'lg:grid-cols-3',
            )}
        >
            {tours.map((tour) => (
                <TourCard key={tour.slug} tour={tour} canBook={canBook} guests={guests} isAlone={tours.length === 1} />
            ))}
        </ul>
    );
}

/** What to expect of a trip that nobody can book now. */
function whenText({ opens_on, expected_when }: Tour): string {
    if (opens_on) {
        return `Booking opens on ${formatShortDay(opens_on)}`;
    }

    return expected_when ? `Planned for ${expected_when}` : 'No open dates right now.';
}

/** A trip in a list, with its photo, its price and the next dates. */
export function TourCard({ tour, canBook, guests = 1, isAlone = false }: Props) {
    const where = [tour.place, tour.country].filter(Boolean).join(', ');
    const page = `/tours/${tour.slug}`;

    return (
        <li
            data-slot="tour"
            data-alone={isAlone || undefined}
            className={cn(
                'group relative grid content-start gap-5',
                isAlone && 'md:grid-cols-[3fr_2fr] md:items-center md:gap-12',
            )}
        >
            <div data-slot="tour-photo" className="relative">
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
                <span
                    data-slot="tour-label"
                    className="absolute top-4 left-4 rounded-pill bg-white px-3.5 py-1.5 text-sm font-semibold"
                >
                    {plural(Math.max(tour.days, 1), 'day')}
                    {where && ` in ${where}`}
                </span>
            </div>
            <div data-slot="tour-words" className="grid content-start gap-4">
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
                        <span className="text-lg font-bold">{formatPrice(tour.price_centavos)}</span> per guest{' '}
                        <GuidePrice centavos={tour.price_centavos} />
                    </p>
                    {(tour.score || tour.activity_level) && (
                        <p className="flex flex-wrap gap-x-5 gap-y-1">
                            {tour.score && <ShortScore score={tour.score} />}
                            {tour.activity_level && <ShortActivity level={tour.activity_level} />}
                        </p>
                    )}
                </div>
                {tour.dates.length === 0 ? (
                    <p className={tour.opens_on || tour.expected_when ? 'font-medium' : 'text-muted-foreground'}>
                        {whenText(tour)}
                    </p>
                ) : (
                    <ul className="flex flex-wrap gap-2" aria-label={`Dates of ${tour.title}`}>
                        {tour.dates.map((date) => (
                            <li key={date.id}>
                                <Link
                                    href={canBook ? bookPath(date.id, guests) : page}
                                    className="relative flex min-h-11 items-center gap-2 rounded-pill border px-4 text-[0.9375rem] outline-none transition-colors hover:border-primary hover:bg-primary hover:text-primary-foreground focus-visible:ring-[3px] focus-visible:ring-ring"
                                >
                                    <span className="font-semibold">{formatShortDay(date.departs_on)}</span>
                                    <span className="sr-only">
                                        at {formatTime(date.departure_time, date.time_zone)}
                                    </span>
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
                )}
            </div>
        </li>
    );
}
