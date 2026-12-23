import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { cn } from 'cn';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { DayOffer, DaySeats } from '@/components/date-calendar';
import { toQuery, type TripFilter } from '@/components/trip-filters';
import { Button } from '@/components/ui/button';
import { daysBefore, formatShortDay, plural } from '@/lib/format';

export interface WeekDay {
    day: string;
    /** How many trips have seats for the whole group. */
    trips: number;
    /** The lowest one of those trips. */
    price_centavos: number | null;
    /** The most that one trip still has. */
    seats_left: number;
    is_full: boolean;
}

interface Props {
    week: WeekDay[];
    filters: TripFilter;
    today: string;
}

const later = (day: string, today: string) => (day < today ? today : day);

/** Seven days with their price and seats. A day opens the trips that leave from then on. */
export function WeekStrip({ week, filters, today }: Props) {
    const first = week[0]?.day ?? today;
    const last = week.at(-1)?.day ?? today;
    // The chosen day lands in the middle, so these show the whole week before and after...
    const before = later(daysBefore(first, 4), today);
    const after = daysBefore(last, -4);

    return (
        <section aria-labelledby="week" className="grid gap-3">
            <div className="flex items-center justify-between gap-4">
                <h3 id="week" className="text-lg font-semibold">
                    {formatShortDay(first)} to {formatShortDay(last)}
                </h3>
                <div className="flex gap-2">
                    {filters.date && first > today && (
                        <Arrow label="Earlier days" date={before} filters={filters}>
                            <ChevronLeft />
                        </Arrow>
                    )}
                    <Arrow label="Later days" date={after} filters={filters}>
                        <ChevronRight />
                    </Arrow>
                </div>
            </div>
            <ul data-slot="week" className="grid grid-cols-7 overflow-hidden rounded-2xl border sm:rounded-3xl">
                {week.map((day) => {
                    const isChosen = day.day === filters.date;
                    const content = (
                        <>
                            <span className="text-xs font-medium sm:text-sm">
                                {formatShortDay(day.day).slice(0, 3)}
                                <span className="sr-only">{formatShortDay(day.day).slice(3).replace(/\d+$/, '')}</span>
                            </span>
                            <span className="text-xl font-bold tabular-nums sm:text-2xl">
                                {Number(day.day.slice(8))}
                                <span className="sr-only">,</span>
                            </span>
                            <DayOffer price={day.price_centavos} isLowest={day.trips > 1}>
                                {offer(day)}
                            </DayOffer>
                        </>
                    );
                    const cell = 'relative grid h-full justify-items-center gap-0.5 px-0.5 py-3 text-center sm:py-4';

                    return (
                        <li key={day.day} className="border-l first:border-l-0">
                            {day.trips > 0 ? (
                                <Link
                                    href="/"
                                    data={toQuery({ ...filters, date: day.day })}
                                    preserveScroll
                                    preserveState
                                    aria-current={isChosen ? 'date' : undefined}
                                    className={cn(
                                        cell,
                                        'outline-none transition-colors focus-visible:inset-ring-[3px] focus-visible:inset-ring-ring',
                                        isChosen
                                            ? 'bg-primary text-primary-foreground focus-visible:inset-ring-white'
                                            : 'bg-(--brand-tint) hover:bg-(--brand-line)',
                                    )}
                                >
                                    {content}
                                </Link>
                            ) : (
                                <div
                                    className={cn(
                                        cell,
                                        'text-muted-foreground',
                                        isChosen && 'inset-ring-2 inset-ring-primary',
                                    )}
                                >
                                    {content}
                                </div>
                            )}
                        </li>
                    );
                })}
            </ul>
        </section>
    );
}

function offer({ trips, seats_left, is_full }: WeekDay): ReactNode {
    if (trips > 1) {
        return (
            <>
                {trips} trips<span className="sr-only">, up to {plural(seats_left, 'seat')} left</span>
            </>
        );
    }

    if (seats_left > 0) {
        return trips === 1 ? (
            <DaySeats count={seats_left} />
        ) : (
            <>
                Only {seats_left}
                <span className="sr-only"> {seats_left === 1 ? 'seat' : 'seats'} left</span>
            </>
        );
    }

    return is_full ? 'Full' : 'No trip';
}

interface ArrowProps {
    label: string;
    date: string;
    filters: TripFilter;
    children: ReactNode;
}

function Arrow({ label, date, filters, children }: ArrowProps) {
    return (
        <Button asChild data-bright variant="outline" size="icon" className="size-11">
            <Link href="/" data={toQuery({ ...filters, date })} preserveScroll preserveState aria-label={label}>
                {children}
            </Link>
        </Button>
    );
}
