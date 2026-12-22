import { Link, useForm, usePage } from '@inertiajs/react';
import { CountInput } from '@/components/count-input';
import { CalendarDay } from '@/components/tour-dates';
import { TourPicture } from '@/components/tour-picture';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { LooseMat } from '@/components/weave';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDay, formatPesos, formatTime, plural } from '@/lib/format';
import type { PackagePhoto, SharedProps, TripDate } from '@/types';

interface Tour {
    slug: string;
    title: string;
    summary: string | null;
    days: number;
    price_centavos: number;
    photo: PackagePhoto | null;
    dates: (TripDate & { seats_left: number })[];
    more_dates: number;
}

interface Props {
    tours: Tour[];
    filters: { date: string | null; guests: number };
    today: string;
    can_book: boolean;
}

export default function Tours({ tours, filters, today, can_book }: Props) {
    const isFiltered = filters.date !== null || filters.guests > 1;

    return (
        <SiteLayout header={<Finder filters={filters} today={today} />}>
            <section aria-labelledby="tours" className="mx-auto grid max-w-6xl gap-12 px-5 pt-14 sm:px-8">
                <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
                    <h2 id="tours" className="text-3xl font-bold tracking-tight" aria-live="polite">
                        {heading(tours.length, filters)}
                    </h2>
                    {isFiltered && (
                        <Link
                            href="/"
                            preserveScroll
                            className="flex min-h-11 items-center underline underline-offset-4"
                        >
                            Show all trips
                        </Link>
                    )}
                </div>
                {tours.length === 0 ? (
                    <NothingFound isFiltered={isFiltered} />
                ) : (
                    <ul className="grid gap-16">
                        {tours.map((tour, index) => (
                            <TourRow key={tour.slug} tour={tour} canBook={can_book} isFirst={index === 0} />
                        ))}
                    </ul>
                )}
            </section>
        </SiteLayout>
    );
}

function heading(count: number, { date, guests }: Props['filters']): string {
    if (count === 0) {
        return 'No trips found';
    }

    const who = guests > 1 ? ` for ${plural(guests, 'guest')}` : '';

    return date
        ? `${plural(count, 'trip')}${who} from ${formatDay(date)}`
        : `${plural(count, 'trip')}${who} you can book`;
}

function Finder({ filters, today }: Pick<Props, 'filters' | 'today'>) {
    const { site } = usePage<SharedProps>().props;
    const form = useForm({ date: filters.date ?? '', guests: filters.guests });

    return (
        <div className="relative mx-auto max-w-6xl px-5 pb-14 pt-8 sm:px-8 lg:pb-24 lg:pt-16">
            <LooseMat className="absolute -right-10 inset-y-0 -z-10 hidden h-full w-[44vw] max-w-none md:block lg:w-[34rem] xl:-right-24" />
            <div className="grid max-w-xl gap-8 lg:max-w-2xl">
                <div className="grid gap-4">
                    <h1 className="max-w-[12ch] text-[clamp(2.75rem,9vw,5.25rem)] font-bold leading-[0.95] tracking-[-0.03em]">
                        When do you want to go?
                    </h1>
                    <p className="max-w-[34ch] text-lg">
                        Choose a day and how many you are. See which {site.name} trips still have seats for everyone.
                    </p>
                </div>
                <form
                    className="grid gap-4 rounded-lg bg-white p-4 text-foreground sm:grid-cols-[1fr_auto_auto] sm:items-end sm:p-5 md:max-w-lg lg:max-w-xl"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.transform(({ date, guests }) => ({
                            ...(date && { date }),
                            ...(guests > 1 && { guests }),
                        }));
                        form.get('/', { preserveScroll: true, preserveState: true });
                    }}
                >
                    <div className="grid gap-2">
                        <Label htmlFor="date">Leaving on or after</Label>
                        <Input
                            id="date"
                            type="date"
                            min={today}
                            className="h-11"
                            value={form.data.date}
                            onChange={(event) => form.setData('date', event.target.value)}
                        />
                    </div>
                    <div className="grid gap-2">
                        <Label htmlFor="guests">Guests</Label>
                        <CountInput
                            id="guests"
                            name="guests"
                            value={form.data.guests}
                            onChange={(guests) => form.setData('guests', guests)}
                        />
                    </div>
                    <Button type="submit" className="h-11 px-6 text-base" disabled={form.processing}>
                        See trips
                    </Button>
                </form>
            </div>
            <LooseMat className="-mx-5 -mb-14 mt-10 h-20 w-[calc(100%+2.5rem)] sm:-mx-8 sm:w-[calc(100%+4rem)] md:hidden" />
        </div>
    );
}

function TourRow({ tour, canBook, isFirst }: { tour: Tour; canBook: boolean; isFirst: boolean }) {
    const page = `/tours/${tour.slug}`;

    return (
        <li className="grid gap-6 md:grid-cols-[5fr_6fr] md:gap-10">
            <TourPicture
                photo={tour.photo}
                title={tour.title}
                sizes="(min-width: 1152px) 31rem, (min-width: 768px) 42vw, 92vw"
                eager={isFirst}
                className="aspect-[4/3] rounded-lg"
            />
            <div className="grid content-start gap-4">
                <div className="grid gap-2">
                    <h3 className="text-[1.75rem] font-bold leading-tight tracking-tight">
                        <Link
                            href={page}
                            className="rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        >
                            {tour.title}
                        </Link>
                    </h3>
                    <p className="font-medium">
                        {tour.days > 1 ? `${tour.days} days` : '1 day'}
                        <span aria-hidden="true"> · </span>
                        {formatPesos(tour.price_centavos)} per guest
                    </p>
                    {tour.summary && <p className="max-w-[60ch] text-muted-foreground">{tour.summary}</p>}
                </div>
                <ul className="flex flex-wrap gap-3" aria-label={`Dates of ${tour.title}`}>
                    {tour.dates.map((date) => (
                        <li key={date.id}>
                            <Link
                                href={canBook ? `/book/${date.id}` : page}
                                className="grid min-w-24 justify-items-center gap-2 rounded-lg border border-(--brand-line) bg-(--brand-tint) px-3 py-3 outline-none transition-colors hover:border-primary hover:bg-white focus-visible:ring-[3px] focus-visible:ring-ring/50"
                            >
                                <CalendarDay day={date.departs_on} />
                                <span className="sr-only">at {formatTime(date.departure_time)}</span>
                                <span className="text-[0.8125rem] tabular-nums">
                                    {plural(date.seats_left, 'seat')} left
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
                <Link
                    href={page}
                    className="flex min-h-11 w-fit items-center font-medium text-primary underline underline-offset-4"
                >
                    {tour.more_dates > 0
                        ? `See the trip and ${plural(tour.more_dates, 'more date')}`
                        : 'See what the trip includes'}
                    <span className="sr-only">: {tour.title}</span>
                </Link>
            </div>
        </li>
    );
}

function NothingFound({ isFiltered }: { isFiltered: boolean }) {
    return (
        <div className="grid max-w-prose gap-2 text-lg">
            {isFiltered ? (
                <p>
                    No trip from that day has enough seats. Try an earlier day, fewer guests, or ask us about your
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
