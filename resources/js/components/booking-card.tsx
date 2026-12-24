import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { CountInput } from '@/components/count-input';
import { CurrencyChoice, CurrencyNote, GuidePrice } from '@/components/guide-price';
import { bookPath, seatsText } from '@/components/tour-dates';
import { Button } from '@/components/ui/button';
import { formatDay, formatDays, formatPrice, formatTime, plural, rateName } from '@/lib/format';
import type { Extra, Rate, SaleDate, SharedProps } from '@/types';

/** A date with what each kind of guest pays on it. */
export type TourDate = SaleDate & { rates: Rate[] };

interface Props {
    /** The usual prices, for when no date is chosen. */
    rates: Rate[];
    extras: Extra[];
    /** Everything that leaves on the chosen day. */
    dates: TourDate[];
    canBook: boolean;
    maxGuests: number;
}

/** What the chosen day costs for a group, and the way to book it. */
export function BookingCard({ rates, extras, dates, canBook, maxGuests }: Props) {
    const [chosen, setChosen] = useState<number>();
    const [wanted, setWanted] = useState(1);
    const date =
        dates.find(({ id }) => id === chosen) ?? dates.find(({ availability }) => availability === 'open') ?? dates[0];

    return (
        <div className="grid gap-5">
            <Prices rates={date?.rates ?? rates} />
            {date && (
                <section aria-labelledby="chosen" className="grid gap-4 border-t pt-5">
                    <div className="grid gap-1" aria-live="polite">
                        <h2 id="chosen" className="text-xl font-bold tracking-tight text-balance">
                            {formatDays(date.departs_on, date.last_day)}
                        </h2>
                        {dates.length === 1 && (
                            <p>
                                Leaves at {formatTime(date.departure_time, date.time_zone)}. {seatsText(date)}.
                            </p>
                        )}
                    </div>
                    {dates.length > 1 && (
                        <fieldset className="grid gap-2">
                            <legend className="pb-2 font-semibold">What time?</legend>
                            {dates.map((option) => (
                                <label
                                    key={option.id}
                                    className="flex min-h-11 cursor-pointer items-center gap-3 rounded-2xl border px-4 py-2 has-checked:border-primary has-checked:bg-(--brand-tint)"
                                >
                                    <input
                                        type="radio"
                                        name="departure"
                                        className="size-4 accent-primary"
                                        checked={option.id === date.id}
                                        onChange={() => setChosen(option.id)}
                                    />
                                    <span className="font-semibold">
                                        {formatTime(option.departure_time, option.time_zone)}
                                    </span>
                                    <span className="ml-auto text-right tabular-nums">{seatsText(option)}</span>
                                </label>
                            ))}
                        </fieldset>
                    )}
                    {canBook ? (
                        <Booking
                            date={date}
                            guests={Math.max(1, Math.min(wanted, date.seats_left, maxGuests))}
                            most={Math.min(date.seats_left, maxGuests)}
                            hasOtherPrices={rates.length > 1}
                            onGuests={setWanted}
                        />
                    ) : (
                        <p>
                            <a href="#contact" className="font-medium underline underline-offset-4">
                                Contact us to book
                            </a>
                            . We don't take bookings on this site yet.
                        </p>
                    )}
                </section>
            )}
            {extras.length > 0 && (
                <section aria-labelledby="extras" className="grid gap-1 border-t pt-4">
                    <h2 id="extras" className="font-semibold">
                        You can add
                    </h2>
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
        </div>
    );
}

interface BookingProps {
    date: SaleDate;
    guests: number;
    most: number;
    hasOtherPrices: boolean;
    onGuests: (guests: number) => void;
}

function Booking({ date, guests, most, hasOtherPrices, onGuests }: BookingProps) {
    const { site } = usePage<SharedProps>().props;

    if (date.availability === 'full') {
        return (
            <Button asChild className="h-12 text-base font-semibold">
                <Link href={`/waiting-list/${date.id}`}>
                    <span>
                        Tell me when seats are free
                        <span className="sr-only"> on {formatDay(date.departs_on)}</span>
                    </span>
                </Link>
            </Button>
        );
    }

    if (date.availability !== 'open') {
        return (
            <p>
                {date.availability === 'not_yet'
                    ? 'Come back then, or choose another day.'
                    : 'Choose another day to book.'}
            </p>
        );
    }

    return (
        <>
            <div className="flex items-center justify-between gap-4">
                <label htmlFor="group" className="font-semibold">
                    Guests
                </label>
                <CountInput
                    id="group"
                    name="guests"
                    value={guests}
                    onChange={(count) => onGuests(Math.max(1, Math.min(count, most)))}
                />
            </div>
            <dl className="flex items-baseline justify-between gap-4" aria-live="polite">
                <dt>
                    {formatPrice(date.price_centavos)} × {plural(guests, 'guest')}
                </dt>
                <dd className="grid justify-items-end">
                    <span className="text-2xl font-bold tracking-tight tabular-nums">
                        {formatPrice(date.price_centavos * guests)}
                    </span>
                    <GuidePrice centavos={date.price_centavos * guests} />
                </dd>
            </dl>
            <Button asChild className="h-12 text-base font-semibold">
                <Link href={bookPath(date.id, guests)}>
                    <span>
                        Book<span className="sr-only"> {formatDay(date.departs_on)}</span> for {plural(guests, 'guest')}
                    </span>
                </Link>
            </Button>
            <p className="text-sm text-muted-foreground">
                {hasOtherPrices && 'At the standard price. You choose each guest’s price on the next page. '}
                {site.has.payments ? 'You see how to pay after you book.' : 'You pay nothing on this site.'}
            </p>
        </>
    );
}

function Prices({ rates }: { rates: Rate[] }) {
    return (
        <section aria-labelledby="prices" className="grid gap-1">
            <h2 id="prices" className="font-semibold">
                Price per guest
            </h2>
            <dl className="grid gap-1">
                {rates.map((rate, index) => (
                    <div key={rate.name ?? ''} className="flex items-baseline justify-between gap-4">
                        <dt>{rateName(rate.name)}</dt>
                        <dd className="grid justify-items-end">
                            <span
                                className={`font-bold tracking-tight tabular-nums ${index === 0 ? 'text-3xl' : 'text-xl'}`}
                            >
                                {formatPrice(rate.price_centavos)}
                            </span>
                            <GuidePrice centavos={rate.price_centavos} />
                        </dd>
                    </div>
                ))}
            </dl>
            <p className="text-sm text-muted-foreground">In Philippine pesos. This is the full price.</p>
            <div className="grid gap-1 pt-1 text-sm text-muted-foreground">
                <CurrencyChoice />
                <p role="status" className="empty:hidden">
                    <CurrencyNote />
                </p>
            </div>
        </section>
    );
}
