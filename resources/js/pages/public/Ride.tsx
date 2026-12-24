import { Link, router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { Clock, UserRound, Users } from 'lucide-react';
import { useState } from 'react';
import { CountInput } from '@/components/count-input';
import { Fact } from '@/components/fact';
import { FreeDays } from '@/components/free-days';
import { Gallery } from '@/components/gallery';
import { CurrencyChoice, CurrencyNote, GuidePrice } from '@/components/guide-price';
import { RidePrice } from '@/components/ride-price';
import { ShareButton } from '@/components/share-button';
import { BackLink } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDay, formatMinutes, formatPrice, formatTime, plural, zoneName } from '@/lib/format';
import type { PackagePhoto, Ride as RideShape, SharedProps } from '@/types';

interface Props {
    ride: RideShape;
    photos: PackagePhoto[];
    /** The days with a time at which a van is free for this many guests. */
    free_days: string[];
    day: string | null;
    /** The free times of the chosen day, such as "14:30". */
    times: string[];
    guests: number;
    can_book: boolean;
}

const sectionTitle = 'text-[clamp(1.75rem,3.5vw,2.5rem)] leading-tight font-bold tracking-[-0.03em]';

export default function Ride({ ride, photos, free_days, day, times, guests, can_book }: Props) {
    const [chosenTime, setChosenTime] = useState<string | null>(null);
    const [wanted, setWanted] = useState(guests);
    const [isLoading, setIsLoading] = useState(false);
    // The van that was free may be too small for the guests they add...
    const time = chosenTime && times.includes(chosenTime) ? chosenTime : null;

    const ask = (choice: { day: string | null; guests: number }) =>
        router.get(
            `/vans/${ride.slug}`,
            { day: choice.day ?? undefined, guests: choice.guests },
            {
                only: ['free_days', 'day', 'times', 'guests'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
                onStart: () => setIsLoading(true),
                onFinish: () => setIsLoading(false),
            },
        );

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-6 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-8">
                <div className="grid gap-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <BackLink href="/vans" label="All rides" />
                        <ShareButton title={ride.title} label="Share this ride" />
                    </div>
                    <h1 className="max-w-[20ch] text-[clamp(2.25rem,5.5vw,4.25rem)] font-bold leading-[1] tracking-[-0.04em]">
                        {ride.title}
                    </h1>
                    <ul className="flex flex-wrap gap-x-6 gap-y-2 text-lg" aria-label="In short">
                        <Fact icon={Clock}>
                            {ride.goes_to && 'About '}
                            {formatMinutes(ride.minutes)}
                        </Fact>
                        <Fact icon={Users}>Up to {plural(ride.most, 'guest')}</Fact>
                        <Fact icon={UserRound}>With a driver</Fact>
                    </ul>
                </div>
                {photos.length > 0 && <Gallery photos={photos} title={ride.title} trip={ride.slug} />}
                <div className="grid gap-x-20 gap-y-14 pt-4 lg:grid-cols-[1fr_24rem]">
                    <div className="grid min-w-0 content-start gap-12">
                        <section aria-labelledby="days" className="grid scroll-mt-36 gap-5">
                            <h2 id="days" className={sectionTitle}>
                                Choose a day
                            </h2>
                            {free_days.length > 0 ? (
                                <FreeDays
                                    days={free_days}
                                    length={1}
                                    value={day}
                                    onChange={(day) => ask({ day, guests: wanted })}
                                />
                            ) : (
                                <p className="text-lg">
                                    No van is free for {plural(guests, 'guest')} right now. Contact us and we'll help.
                                </p>
                            )}
                        </section>
                        {day && (
                            <section aria-labelledby="times" className="grid scroll-mt-36 gap-5">
                                <h2 id="times" className={sectionTitle}>
                                    Choose a pick-up time
                                </h2>
                                <p>
                                    {formatDay(day)}, {zoneName(ride.time_zone)}.
                                </p>
                                <Times times={times} value={time} onChange={setChosenTime} isLoading={isLoading} />
                            </section>
                        )}
                    </div>
                    <aside aria-label="Book this ride" className="lg:row-span-2">
                        <div className="grid gap-5 rounded-3xl border bg-white p-5 shadow-float sm:p-6 lg:sticky lg:top-24">
                            <Choice
                                ride={ride}
                                day={day}
                                time={time}
                                guests={wanted}
                                onGuests={(count) => {
                                    const next = Math.max(1, Math.min(count, ride.most));

                                    if (next !== wanted) {
                                        setWanted(next);
                                        ask({ day, guests: next });
                                    }
                                }}
                                canBook={can_book}
                            />
                        </div>
                    </aside>
                    <section aria-labelledby="price" className="grid min-w-0 content-start gap-5">
                        <h2 id="price" className={sectionTitle}>
                            What you pay for
                        </h2>
                        <RidePrice ride={ride} />
                        {ride.description && (
                            <p className="max-w-prose text-lg whitespace-pre-line">{ride.description}</p>
                        )}
                    </section>
                </div>
            </div>
        </SiteLayout>
    );
}

interface TimesProps {
    times: string[];
    value: string | null;
    onChange: (time: string) => void;
    isLoading: boolean;
}

function Times({ times, value, onChange, isLoading }: TimesProps) {
    const parts = [
        { name: 'Morning', times: times.filter((time) => time < '12:00') },
        { name: 'Afternoon', times: times.filter((time) => time >= '12:00' && time < '18:00') },
        { name: 'Evening', times: times.filter((time) => time >= '18:00') },
    ].filter((part) => part.times.length > 0);

    return (
        <div className={cn('grid gap-6 transition-opacity', isLoading && 'opacity-50')} aria-busy={isLoading}>
            {parts.map((part) => (
                <fieldset key={part.name}>
                    <legend className="pb-3 text-lg font-semibold">{part.name}</legend>
                    <div className="grid grid-cols-3 gap-2 sm:grid-cols-5">
                        {part.times.map((time) => (
                            <label
                                key={time}
                                className="flex min-h-11 cursor-pointer items-center justify-center rounded-full border px-3 font-medium whitespace-nowrap tabular-nums transition-colors hover:border-primary has-checked:border-primary has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                            >
                                <input
                                    type="radio"
                                    name="time"
                                    className="sr-only"
                                    checked={time === value}
                                    onChange={() => onChange(time)}
                                />
                                {formatTime(time)}
                            </label>
                        ))}
                    </div>
                </fieldset>
            ))}
        </div>
    );
}

interface ChoiceProps {
    ride: RideShape;
    day: string | null;
    time: string | null;
    guests: number;
    onGuests: (guests: number) => void;
    canBook: boolean;
}

/** What they chose, what it costs, and the way to book it. */
function Choice({ ride, day, time, guests, onGuests, canBook }: ChoiceProps) {
    const { site } = usePage<SharedProps>().props;

    return (
        <>
            <div className="grid gap-1" aria-live="polite">
                <h2 className="text-xl font-bold tracking-tight text-balance">{ride.title}</h2>
                <p>
                    {day ? formatDay(day) : 'No day chosen yet'}
                    {day && (time ? `, pick-up at ${formatTime(time, ride.time_zone)}` : ', no time chosen yet')}
                </p>
            </div>
            <div className="flex items-center justify-between gap-4 border-t pt-5">
                <label htmlFor="group" className="font-semibold">
                    Guests
                    <span className="block text-sm font-normal text-muted-foreground">At most {ride.most}</span>
                </label>
                <CountInput id="group" name="guests" value={guests} onChange={onGuests} />
            </div>
            <div className="flex items-baseline justify-between gap-4 border-t pt-5">
                <p className="font-semibold">The whole van</p>
                <p className="grid justify-items-end">
                    <span className="text-3xl font-bold tracking-tight tabular-nums">
                        {formatPrice(ride.price_centavos)}
                    </span>
                    <GuidePrice centavos={ride.price_centavos} />
                </p>
            </div>
            {!canBook ? (
                <p>
                    <a href="#contact" className="font-medium underline underline-offset-4">
                        Contact us to book
                    </a>
                    . We don't take bookings on this site yet.
                </p>
            ) : day && time ? (
                <Button asChild className="h-12 text-base font-semibold">
                    <Link href={`/vans/${ride.slug}/book?day=${day}&time=${encodeURIComponent(time)}&guests=${guests}`}>
                        Book this ride
                    </Link>
                </Button>
            ) : (
                <Button asChild className="h-12 text-base font-semibold">
                    <a href={day ? '#times' : '#days'}>{day ? 'Choose a pick-up time' : 'Choose a day'}</a>
                </Button>
            )}
            <div className="grid gap-1 text-sm text-muted-foreground">
                {canBook && (
                    <p>{site.has.payments ? 'You see how to pay after you book.' : 'You pay nothing on this site.'}</p>
                )}
                <p>In Philippine pesos, with the driver.</p>
                <CurrencyChoice />
                <p role="status" className="empty:hidden">
                    <CurrencyNote />
                </p>
            </div>
        </>
    );
}
