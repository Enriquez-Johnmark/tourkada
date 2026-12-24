import { cn } from 'cn';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { Button } from '@/components/ui/button';
import { formatMonth, formatPrice, formatShortDay, plural } from '@/lib/format';
import type { Availability, SaleDate } from '@/types';

interface Props {
    /** In order. Several can leave on one day. */
    dates: SaleDate[];
    /** The chosen day. */
    value: string | null;
    onChange: (day: string) => void;
}

/** Why a day can't be booked, short enough for a phone. The booking card says it in full. */
const reasons: Record<Exclude<Availability, 'open'>, string> = {
    full: 'Full',
    closed: 'Closed',
    not_yet: 'Later',
    paused: 'Paused',
    cancelled: 'No trip',
};

export const weekdays = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

/** A month at a time, with the price and the seats left on each day that the trip leaves. */
export function DateCalendar({ dates, value, onChange }: Props) {
    const months = [...new Set(dates.map(({ departs_on }) => departs_on.slice(0, 7)))];
    const [month, setMonth] = useState((value ?? dates[0]?.departs_on ?? '').slice(0, 7));
    const position = months.indexOf(month);
    const [first] = dates;
    // Weeks before the first trip have nothing to choose...
    const weeks = weeksOf(month).filter((week) => week.some((day) => day && first && day >= first.departs_on));

    return (
        <div className="grid gap-4">
            <div className="flex items-center justify-between gap-4">
                <p className="text-xl font-bold tracking-tight" aria-live="polite">
                    {formatMonth(month)}
                </p>
                <div className="flex gap-2">
                    <Turn label="Earlier dates" to={months[position - 1]} onTurn={setMonth}>
                        <ChevronLeft />
                    </Turn>
                    <Turn label="Later dates" to={months[position + 1]} onTurn={setMonth}>
                        <ChevronRight />
                    </Turn>
                </div>
            </div>
            <table className="w-full table-fixed border-separate border-spacing-0.5 sm:border-spacing-1.5">
                <caption className="sr-only">Days this trip leaves in {formatMonth(month)}</caption>
                <thead>
                    <tr>
                        {weekdays.map((name) => (
                            <th key={name} scope="col" className="pb-1 text-sm font-medium text-muted-foreground">
                                <span className="sr-only">{name}</span>
                                <span aria-hidden="true">{name.slice(0, 3)}</span>
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {weeks.map((week, index) => (
                        <tr key={index}>
                            {week.map((day, column) => (
                                <td key={column} className="h-[4.25rem] p-0 sm:h-20">
                                    {day && (
                                        <Day
                                            day={day}
                                            dates={dates.filter(({ departs_on }) => departs_on === day)}
                                            isChosen={day === value}
                                            onChoose={onChange}
                                        />
                                    )}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
            <p className="text-sm text-muted-foreground">Prices are in Philippine pesos, for each guest.</p>
        </div>
    );
}

interface TurnProps {
    label: string;
    /** The next month in this direction that has dates. */
    to?: string;
    onTurn: (month: string) => void;
    children: ReactNode;
}

export function Turn({ label, to, onTurn, children }: TurnProps) {
    return (
        <Button
            type="button"
            data-bright
            variant="outline"
            size="icon"
            className="size-11"
            disabled={!to}
            aria-label={to ? `${label}, ${formatMonth(to)}` : label}
            onClick={() => to && onTurn(to)}
        >
            {children}
        </Button>
    );
}

interface DayProps {
    day: string;
    dates: SaleDate[];
    isChosen: boolean;
    onChoose: (day: string) => void;
}

function Day({ day, dates, isChosen, onChoose }: DayProps) {
    const number = Number(day.slice(8));
    const open = dates.filter(({ availability }) => availability === 'open');
    const [first] = dates;

    if (!first) {
        return (
            <span className="grid h-full place-items-start justify-center pt-2 text-muted-foreground">{number}</span>
        );
    }

    const price = open.length > 0 ? Math.min(...open.map(({ price_centavos }) => price_centavos)) : null;
    const seats = Math.max(0, ...open.map(({ seats_left }) => seats_left));
    const availability = open.length > 0 ? 'open' : first.availability;

    return (
        <button
            type="button"
            aria-pressed={isChosen}
            onClick={() => onChoose(day)}
            className={cn(
                'relative grid size-full content-center justify-items-center gap-0.5 rounded-xl outline-none transition-colors focus-visible:ring-[3px] focus-visible:ring-ring sm:rounded-2xl',
                isChosen && price !== null && 'bg-primary text-primary-foreground',
                isChosen && price === null && 'bg-(--brand-tint) text-foreground ring-2 ring-primary',
                !isChosen && price !== null && 'bg-(--brand-tint) hover:bg-(--brand-line)',
                !isChosen && price === null && 'border border-dashed text-muted-foreground hover:border-solid',
            )}
        >
            <span className="text-lg leading-tight font-bold tabular-nums">
                <span className="sr-only">{formatShortDay(day).replace(/\d+$/, '')}</span>
                {number}
                <span className="sr-only">,</span>
            </span>
            <DayOffer price={price}>
                {availability === 'open' ? <DaySeats count={seats} /> : reasons[availability]}
                {dates.length > 1 && <span className="sr-only">, {plural(dates.length, 'time')}</span>}
            </DayOffer>
        </button>
    );
}

interface DayOfferProps {
    price: number | null;
    /** Another trip on the same day costs more. */
    isLowest?: boolean;
    children: ReactNode;
}

/**
 * What a day offers, in a space as narrow as a phone's screen divided by seven. What doesn't fit there is still read
 * aloud, in the order of what shows, so that someone can also choose the day by saying it.
 */
export function DayOffer({ price, isLowest = false, children }: DayOfferProps) {
    return (
        <span className="grid justify-items-center text-xs leading-tight tabular-nums sm:text-sm">
            {price !== null && (
                <span className="font-semibold">
                    <span className="max-sm:sr-only">₱</span>
                    {formatPrice(price).replace('₱', '')}
                    <span className="sr-only"> per guest{isLowest && ' or more'},</span>
                </span>
            )}
            <span>{children}</span>
        </span>
    );
}

/** "14 left" on a phone, and "14 seats left" where there is room. */
export function DaySeats({ count }: { count: number }) {
    return (
        <>
            {count} <span className="max-sm:sr-only">{count === 1 ? 'seat ' : 'seats '}</span>left
        </>
    );
}

/** The days of a month in rows of seven, from Sunday, with gaps before the first day and after the last. */
export function weeksOf(month: string): (string | null)[][] {
    const first = new Date(`${month}-01T00:00:00Z`);
    const length = new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth() + 1, 0)).getUTCDate();
    const cells = [
        ...Array<null>(first.getUTCDay()).fill(null),
        ...Array.from({ length }, (_, index) => `${month}-${String(index + 1).padStart(2, '0')}`),
    ];

    return Array.from({ length: Math.ceil(cells.length / 7) }, (_, week) =>
        Array.from({ length: 7 }, (_, day) => cells[week * 7 + day] ?? null),
    );
}
