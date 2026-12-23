import { cn } from 'cn';
import { Globe, type LucideIcon, RotateCcw, Store, UserRound } from 'lucide-react';
import { useState } from 'react';
import { plural } from '@/lib/format';

const SEATS = 12;

type Place = 'website' | 'agent' | 'office';

const places: Record<Place, { name: string; action: string; guests: number; icon: LucideIcon; seat: string }> = {
    website: {
        name: 'Your website',
        action: 'Book 2 seats',
        guests: 2,
        icon: Globe,
        seat: 'fill-white text-foreground',
    },
    agent: {
        name: 'An agent',
        action: 'Book 3 seats',
        guests: 3,
        icon: UserRound,
        seat: 'fill-[oklch(from_var(--primary)_0.82_0.07_h)] text-foreground',
    },
    office: {
        name: 'Your office',
        action: 'Book 1 seat',
        guests: 1,
        icon: Store,
        seat: 'fill-[oklch(0.86_0.11_85)] text-foreground',
    },
};

const START: Place[] = ['website', 'website', 'office'];

/** One boat that three places sell at the same time, to try. It shows how the real seat count works. */
export function SeatDemo() {
    const [taken, setTaken] = useState(START);
    const left = SEATS - taken.length;

    return (
        <section aria-label="Try it: one boat, sold in three places" className="grid gap-6">
            <Boat taken={taken} />
            <div className="flex min-h-11 items-center justify-between gap-4">
                <p role="status" className="text-lg font-semibold sm:text-2xl">
                    {left === 0 ? 'Full, everywhere at once.' : `${plural(left, 'seat')} left, everywhere.`}
                </p>
                {taken.length > START.length && (
                    <button
                        type="button"
                        className="flex min-h-11 shrink-0 items-center gap-2 rounded-full px-3 font-medium outline-none hover:bg-white/10 focus-visible:ring-[3px] focus-visible:ring-white"
                        onClick={() => setTaken(START)}
                    >
                        <RotateCcw aria-hidden className="size-4" />
                        Start again
                    </button>
                )}
            </div>
            <ul className="grid gap-px overflow-hidden rounded-3xl bg-white/25 sm:grid-cols-3">
                {(Object.keys(places) as Place[]).map((place) => {
                    const { name, action, guests, icon: Icon, seat } = places[place];
                    const fits = guests <= left;
                    const label = fits ? action : left === 0 ? 'Full' : `Only ${left} left`;

                    return (
                        <li key={place} className="flex items-center gap-4 bg-(--brand-deep) p-4 sm:grid sm:p-5">
                            <p className="flex flex-1 items-center gap-3 font-medium">
                                <svg viewBox="0 0 28 28" aria-hidden className={cn('size-7 shrink-0', seat)}>
                                    <rect width="28" height="28" rx="8" />
                                    <Icon x="6" y="6" width="16" height="16" fill="none" />
                                </svg>
                                {name}
                            </p>
                            <button
                                type="button"
                                // It stays reachable with the keyboard, so nobody loses their place on the page...
                                aria-disabled={!fits}
                                aria-label={`${name}: ${label}`}
                                className="min-h-11 rounded-full bg-white px-5 font-semibold text-foreground outline-none transition-colors hover:bg-white/90 focus-visible:ring-[3px] focus-visible:ring-white/60 aria-disabled:cursor-not-allowed aria-disabled:bg-white/15 aria-disabled:text-white"
                                onClick={() =>
                                    fits && setTaken([...taken, ...Array.from({ length: guests }, () => place)])
                                }
                            >
                                {label}
                            </button>
                        </li>
                    );
                })}
            </ul>
        </section>
    );
}

/** A bangka from above: a narrow hull with an outrigger on each side. */
function Boat({ taken }: { taken: Place[] }) {
    return (
        <svg viewBox="0 0 640 250" aria-hidden className="h-auto w-full overflow-visible">
            <g fill="none" stroke="white" strokeLinecap="round">
                <path d="M70 18 Q320 4 570 18" strokeWidth="7" />
                <path d="M70 232 Q320 246 570 232" strokeWidth="7" />
                {[170, 320, 470].map((x) => (
                    <path key={x} d={`M${x} 11 Q${x + 10} 125 ${x} 239`} strokeWidth="4" strokeOpacity="0.55" />
                ))}
            </g>
            <path
                d="M8 125 C70 62 150 52 320 52 S570 62 632 125 C570 188 490 198 320 198 S70 188 8 125 Z"
                fill="var(--brand-deep)"
                stroke="white"
                strokeWidth="4"
            />
            {Array.from({ length: SEATS }, (_, index) => {
                const place = taken[index];
                const x = 122 + Math.floor(index / 2) * 68;
                const y = index % 2 === 0 ? 71 : 131;

                return (
                    <g key={index} transform={`translate(${x} ${y})`}>
                        {place ? (
                            <Seat place={place} />
                        ) : (
                            <rect
                                width="52"
                                height="48"
                                rx="13"
                                fill="none"
                                stroke="white"
                                strokeOpacity="0.5"
                                strokeWidth="2"
                                strokeDasharray="5 6"
                            />
                        )}
                    </g>
                );
            })}
        </svg>
    );
}

function Seat({ place }: { place: Place }) {
    const { icon: Icon, seat } = places[place];

    return (
        <g className={cn('board', seat)}>
            <rect width="52" height="48" rx="13" />
            <Icon x="13" y="11" width="26" height="26" fill="none" />
        </g>
    );
}
