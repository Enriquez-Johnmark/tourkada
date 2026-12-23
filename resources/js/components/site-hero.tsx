import { Link, useForm, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { Search } from 'lucide-react';
import { useState } from 'react';
import { CountInput } from '@/components/count-input';
import { IslandChart } from '@/components/island-chart';
import type { Tour } from '@/components/tour-card';
import { TourPicture } from '@/components/tour-picture';
import { toQuery, type TripFilter } from '@/components/trip-filters';
import { Button } from '@/components/ui/button';
import { formatShortDay, plural } from '@/lib/format';
import { photoSources } from '@/lib/pictures';
import type { Photo, SharedProps } from '@/types';

/** What the company chose for the top of its site. */
export interface FirstPage {
    headline: string | null;
    text: string | null;
    photo: Photo | null;
}

interface Props {
    words: Pick<FirstPage, 'headline' | 'text'>;
    photo: { src: string; srcSet?: string; alt: string } | null;
    tours: Tour[];
    filters: TripFilter;
    today: string;
    /** The preview is inside a page with a title of its own. */
    headlineAs?: 'h1' | 'p';
}

/** What a site says until its company writes something else. */
export const usualHeadline = 'When do you want to go?';
export const usualText = (company: string) =>
    `Choose a day and how many you are. See which ${company} trips still have seats for everyone.`;

/** A longer headline gets smaller letters, so that the search bar stays on the screen. */
const SHORT_HEADLINE = 30;

/**
 * The top of the first page: the company's own photo, or else the one of the trip that leaves next. Pointing at a trip
 * beside it shows that trip instead.
 */
export function SiteHero({ words, photo, tours, filters, today, headlineAs: Headline = 'h1' }: Props) {
    const { site } = usePage<SharedProps>().props;
    const next = tours.filter((tour) => tour.photo).slice(0, 3);
    const [shown, setShown] = useState<string>();
    // The photo fills the height, so on a phone it is wider than the screen. `public::tours::index` asks for the same.
    const sizes = '(min-width: 1024px) 100vw, 130vw';
    const current = next.find((tour) => tour.slug === shown) ?? (photo ? undefined : next[0]);
    const headline = words.headline || usualHeadline;

    return (
        <div className="px-3 sm:px-4">
            <div className="relative isolate flex min-h-[min(44rem,calc(100svh-6rem))] flex-col justify-end overflow-hidden rounded-4xl bg-primary text-white">
                <div className="settle absolute inset-0 -z-20">
                    {next.length === 0 && !photo && <IslandChart seed={site.name} />}
                    {photo && (
                        <img
                            {...photo}
                            alt={photo.alt}
                            sizes={sizes}
                            fetchPriority="high"
                            className="absolute inset-0 size-full object-cover"
                        />
                    )}
                    {next.map(
                        ({ slug, photo: own }, index) =>
                            own && (
                                <img
                                    key={slug}
                                    {...photoSources(own)}
                                    sizes={sizes}
                                    alt=""
                                    loading={index === 0 && !photo ? 'eager' : 'lazy'}
                                    fetchPriority={index === 0 && !photo ? 'high' : 'low'}
                                    className={cn(
                                        'absolute inset-0 size-full object-cover transition-opacity duration-700',
                                        (index > 0 || photo) && 'hidden lg:block',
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
                            <Headline
                                data-slot="headline"
                                className={cn(
                                    'font-display font-bold tracking-[-0.04em] text-balance wrap-break-word',
                                    headline.length > SHORT_HEADLINE
                                        ? 'max-w-[18ch] text-[clamp(2.25rem,5.5vw,4.25rem)] leading-none'
                                        : 'max-w-[11ch] text-[clamp(3rem,8vw,6rem)] leading-[0.94]',
                                )}
                            >
                                {headline}
                            </Headline>
                            <p className="max-w-[44ch] text-lg sm:text-xl">{words.text || usualText(site.name)}</p>
                        </div>
                        <Finder key={`${filters.date} ${filters.guests}`} filters={filters} today={today} />
                    </div>
                    {next.length > 1 && (
                        <section aria-labelledby="next" className="hidden w-88 gap-3 lg:grid">
                            <h2 id="next" className="px-3 font-semibold">
                                Leaving next
                            </h2>
                            <ul className="grid gap-1" onMouseLeave={() => photo && setShown(undefined)}>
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

/** The day and the number of guests. */
function Finder({ filters, today }: Pick<Props, 'filters' | 'today'>) {
    const form = useForm({ date: filters.date ?? '', guests: filters.guests });

    return (
        <form
            data-slot="finder"
            className="grid max-w-2xl gap-2 rounded-3xl bg-white p-2 text-foreground shadow-float sm:grid-cols-[1fr_auto_auto] sm:items-center sm:rounded-pill"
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
            <div className="relative grid rounded-2xl px-5 py-2 transition-shadow focus-within:ring-[3px] focus-within:ring-ring sm:rounded-pill sm:px-6">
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
