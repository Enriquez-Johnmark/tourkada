import { Link, usePage } from '@inertiajs/react';
import { BedDouble, DoorClosed, Ruler, Users } from 'lucide-react';
import { useState } from 'react';
import { boatPriceText } from '@/components/boat-list';
import { CountInput } from '@/components/count-input';
import { Fact } from '@/components/fact';
import { FreeDays } from '@/components/free-days';
import { Gallery } from '@/components/gallery';
import { CurrencyChoice, CurrencyNote, GuidePrice } from '@/components/guide-price';
import { ShareButton } from '@/components/share-button';
import { BackLink } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Videos } from '@/components/videos';
import { SiteLayout } from '@/layouts/site-layout';
import { daysBefore, formatDays, formatPrice, formatTime, plural } from '@/lib/format';
import type { BoatPrice, PackagePhoto, SharedProps, Video } from '@/types';

interface Trip {
    slug: string;
    title: string;
    days: number;
    departure_time: string;
    time_zone: string;
    price: BoatPrice;
    free_days: string[];
}

interface Props {
    boat: {
        slug: string;
        name: string;
        description: string | null;
        length: string | null;
        cabins: number | null;
        guests: number;
        overnight_guests: number | null;
        videos: Video[];
    };
    photos: PackagePhoto[];
    trips: Trip[];
    /** The place in the list of the trip that someone came from. */
    chosen: number;
    can_book: boolean;
}

const sectionTitle = 'text-[clamp(1.75rem,3.5vw,2.5rem)] leading-tight font-bold tracking-[-0.03em]';

export default function Boat({ boat, photos, trips, chosen, can_book }: Props) {
    const [slug, setSlug] = useState(trips[chosen].slug);
    const [day, setDay] = useState<string | null>(null);
    const [wanted, setWanted] = useState(trips[chosen].price.included_guests);
    const trip = trips.find((option) => option.slug === slug) ?? trips[0];
    const guests = Math.max(1, Math.min(wanted, trip.price.most));

    const chooseTrip = (next: Trip) => {
        setSlug(next.slug);
        // The boat may be free for a day, but not for three...
        setDay(day && next.free_days.includes(day) ? day : null);
    };

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-6 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-8">
                <div className="grid gap-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <BackLink href="/boats" label="All boats" />
                        <ShareButton title={boat.name} label="Share this boat" />
                    </div>
                    <h1 className="max-w-[20ch] text-[clamp(2.25rem,5.5vw,4.25rem)] font-bold leading-[1] tracking-[-0.04em]">
                        {boat.name}
                    </h1>
                    <ul className="flex flex-wrap gap-x-6 gap-y-2 text-lg" aria-label="In short">
                        <Fact icon={Users}>Up to {plural(boat.guests, 'guest')} for a day</Fact>
                        {boat.overnight_guests !== null && (
                            <Fact icon={BedDouble}>{plural(boat.overnight_guests, 'guest')} can sleep on board</Fact>
                        )}
                        {boat.cabins !== null && boat.cabins > 0 && (
                            <Fact icon={DoorClosed}>{plural(boat.cabins, 'cabin')}</Fact>
                        )}
                        {boat.length && <Fact icon={Ruler}>{boat.length} long</Fact>}
                    </ul>
                </div>
                <Gallery photos={photos} title={boat.name} trip={boat.slug} />
                <div className="grid gap-x-20 gap-y-14 pt-4 lg:grid-cols-[1fr_24rem] lg:pt-8">
                    <div className="grid min-w-0 content-start gap-14">
                        <section aria-labelledby="trips" className="grid gap-5">
                            <h2 id="trips" className={sectionTitle}>
                                Choose a trip
                            </h2>
                            <fieldset className="grid gap-3">
                                <legend className="sr-only">Trip</legend>
                                {trips.map((option) => (
                                    <label
                                        key={option.slug}
                                        className="flex cursor-pointer items-start gap-4 rounded-2xl border p-4 has-checked:border-primary has-checked:bg-(--brand-tint) sm:p-5"
                                    >
                                        <input
                                            type="radio"
                                            name="trip"
                                            className="mt-1.5 size-4 shrink-0 accent-primary"
                                            checked={option.slug === trip.slug}
                                            onChange={() => chooseTrip(option)}
                                        />
                                        <span className="grid min-w-0 gap-1">
                                            <span className="text-lg font-semibold">{option.title}</span>
                                            <span>
                                                {plural(option.days, 'day')}.{' '}
                                                <strong>{formatPrice(option.price.price_centavos)}</strong>{' '}
                                                {boatPriceText(option.price)}.
                                            </span>
                                        </span>
                                    </label>
                                ))}
                            </fieldset>
                            <Link
                                href={`/tours/${trip.slug}`}
                                className="flex min-h-11 w-fit items-center font-medium underline underline-offset-4"
                            >
                                Read about {trip.title}
                            </Link>
                        </section>
                        <section aria-labelledby="days" className="grid scroll-mt-36 gap-5">
                            <h2 id="days" className={sectionTitle}>
                                Choose a free day
                            </h2>
                            {trip.free_days.length > 0 ? (
                                <FreeDays
                                    key={trip.slug}
                                    days={trip.free_days}
                                    length={trip.days}
                                    value={day}
                                    onChange={setDay}
                                />
                            ) : (
                                <p className="text-lg">
                                    The boat has no free day for this trip right now. Choose another trip, or contact
                                    us.
                                </p>
                            )}
                        </section>
                    </div>
                    <aside aria-label="Book this boat" className="lg:row-span-2">
                        <div className="grid gap-5 rounded-3xl border bg-white p-5 shadow-float sm:p-6 lg:sticky lg:top-24">
                            <Choice
                                boat={boat.slug}
                                trip={trip}
                                day={day}
                                guests={guests}
                                onGuests={(count) => setWanted(Math.max(1, Math.min(count, trip.price.most)))}
                                canBook={can_book}
                            />
                        </div>
                    </aside>
                    {(boat.description || boat.videos.length > 0) && (
                        <div className="grid min-w-0 content-start gap-14">
                            {boat.description && (
                                <section aria-labelledby="about" className="grid gap-5">
                                    <h2 id="about" className={sectionTitle}>
                                        About the boat
                                    </h2>
                                    <p className="max-w-prose text-lg whitespace-pre-line">{boat.description}</p>
                                </section>
                            )}
                            {boat.videos.length > 0 && (
                                <section aria-labelledby="videos" className="grid gap-5">
                                    <h2 id="videos" className={sectionTitle}>
                                        See it for yourself
                                    </h2>
                                    <Videos videos={boat.videos} photos={photos} trip={boat.name} />
                                </section>
                            )}
                        </div>
                    )}
                </div>
            </div>
        </SiteLayout>
    );
}

interface ChoiceProps {
    boat: string;
    trip: Trip;
    day: string | null;
    guests: number;
    onGuests: (guests: number) => void;
    canBook: boolean;
}

/** What the group chose, what it costs in all, and the way to book it. */
function Choice({ boat, trip, day, guests, onGuests, canBook }: ChoiceProps) {
    const { site } = usePage<SharedProps>().props;
    const { price } = trip;
    const extra = Math.max(guests - price.included_guests, 0);
    const total = price.price_centavos + extra * price.extra_guest_centavos;

    return (
        <>
            <div className="grid gap-1" aria-live="polite">
                <h2 className="text-xl font-bold tracking-tight text-balance">{trip.title}</h2>
                <p>
                    {day
                        ? `${formatDays(day, daysBefore(day, 1 - trip.days))}, leaves at ${formatTime(trip.departure_time, trip.time_zone)}`
                        : 'No day chosen yet'}
                </p>
            </div>
            <div className="flex items-center justify-between gap-4 border-t pt-5">
                <label htmlFor="group" className="font-semibold">
                    Guests
                    <span className="block text-sm font-normal text-muted-foreground">At most {price.most}</span>
                </label>
                <CountInput id="group" name="guests" value={guests} onChange={onGuests} />
            </div>
            <dl className="grid gap-2 border-t pt-5" aria-live="polite">
                <div className="flex items-baseline justify-between gap-4">
                    <dt>The boat, for up to {plural(price.included_guests, 'guest')}</dt>
                    <dd className="tabular-nums">{formatPrice(price.price_centavos)}</dd>
                </div>
                {extra > 0 && (
                    <div className="flex items-baseline justify-between gap-4">
                        <dt>
                            {plural(extra, 'extra guest')} × {formatPrice(price.extra_guest_centavos)}
                        </dt>
                        <dd className="tabular-nums">{formatPrice(extra * price.extra_guest_centavos)}</dd>
                    </div>
                )}
                <div className="flex items-baseline justify-between gap-4 border-t pt-3">
                    <dt className="font-semibold">Total</dt>
                    <dd className="grid justify-items-end">
                        <span className="text-3xl font-bold tracking-tight tabular-nums">{formatPrice(total)}</span>
                        <GuidePrice centavos={total} />
                    </dd>
                </div>
            </dl>
            {!canBook ? (
                <p>
                    <a href="#contact" className="font-medium underline underline-offset-4">
                        Contact us to book
                    </a>
                    . We don't take bookings on this site yet.
                </p>
            ) : day ? (
                <Button asChild className="h-12 text-base font-semibold">
                    <Link href={`/boats/${boat}/book?trip=${trip.slug}&day=${day}&guests=${guests}`}>
                        Book this boat
                    </Link>
                </Button>
            ) : (
                <Button asChild className="h-12 text-base font-semibold">
                    <a href="#days">Choose a free day</a>
                </Button>
            )}
            <div className="grid gap-1 text-sm text-muted-foreground">
                {canBook && (
                    <p>{site.has.payments ? 'You see how to pay after you book.' : 'You pay nothing on this site.'}</p>
                )}
                <p>In Philippine pesos. This is the full price.</p>
                <CurrencyChoice />
                <p role="status" className="empty:hidden">
                    <CurrencyNote />
                </p>
            </div>
        </>
    );
}
