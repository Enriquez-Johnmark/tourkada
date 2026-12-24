import { cn } from 'cn';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Turn, weekdays, weeksOf } from '@/components/date-calendar';
import { daysBefore, formatMonth, formatShortDay } from '@/lib/format';

interface Props {
    /** The days on which the boat can leave, in order. */
    days: string[];
    /** How many days the trip takes. */
    length: number;
    value: string | null;
    onChange: (day: string) => void;
}

/** A month at a time, with the days on which a boat is free. The days of the chosen trip are marked. */
export function FreeDays({ days, length, value, onChange }: Props) {
    const months = useMemo(() => [...new Set(days.map((day) => day.slice(0, 7)))], [days]);
    const [month, setMonth] = useState((value ?? days[0] ?? '').slice(0, 7));
    const position = months.indexOf(month);
    const last = value && daysBefore(value, 1 - length);

    return (
        <div className="grid gap-4">
            <div className="flex items-center justify-between gap-4">
                <p className="text-xl font-bold tracking-tight" aria-live="polite">
                    {formatMonth(month)}
                </p>
                <div className="flex gap-2">
                    <Turn label="Earlier days" to={months[position - 1]} onTurn={setMonth}>
                        <ChevronLeft />
                    </Turn>
                    <Turn label="Later days" to={months[position + 1]} onTurn={setMonth}>
                        <ChevronRight />
                    </Turn>
                </div>
            </div>
            <table className="w-full table-fixed border-separate border-spacing-0.5 sm:border-spacing-1.5">
                <caption className="sr-only">Free days in {formatMonth(month)}</caption>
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
                    {weeksOf(month).map((week, index) => (
                        <tr key={index}>
                            {week.map((day, column) => (
                                <td key={column} className="h-12 p-0 sm:h-14">
                                    {day && (
                                        <Day
                                            day={day}
                                            isFree={days.includes(day)}
                                            isChosen={day === value}
                                            isDuring={Boolean(value && last && day > value && day <= last)}
                                            onChoose={onChange}
                                        />
                                    )}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

interface DayProps {
    day: string;
    isFree: boolean;
    isChosen: boolean;
    /** The chosen trip is still on its way. */
    isDuring: boolean;
    onChoose: (day: string) => void;
}

function Day({ day, isFree, isChosen, isDuring, onChoose }: DayProps) {
    const number = Number(day.slice(8));

    if (!isFree) {
        return (
            <span
                className={cn(
                    'grid size-full place-items-center rounded-xl text-muted-foreground tabular-nums',
                    isDuring ? 'ring-2 ring-primary ring-inset' : 'line-through decoration-muted-foreground/60',
                )}
            >
                {number}
                {!isDuring && <span className="sr-only">, not free</span>}
            </span>
        );
    }

    return (
        <button
            type="button"
            aria-pressed={isChosen}
            aria-label={formatShortDay(day)}
            onClick={() => onChoose(day)}
            className={cn(
                'grid size-full place-items-center rounded-xl text-lg font-bold tabular-nums outline-none transition-colors focus-visible:ring-[3px] focus-visible:ring-ring',
                isChosen ? 'bg-primary text-primary-foreground' : 'bg-(--brand-tint) hover:bg-(--brand-line)',
                isDuring && 'ring-2 ring-primary ring-inset',
            )}
        >
            {number}
        </button>
    );
}
