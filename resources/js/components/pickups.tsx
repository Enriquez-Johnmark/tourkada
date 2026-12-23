import { Field } from '@/components/field';
import { formatDay, formatTime, plural, telLink } from '@/lib/format';
import type { Pickup } from '@/types';

/** Where and when they wait. A pick-up on the day before the trip says so. */
export function pickupText({ place, day, time }: Pickup, departsOn: string): string {
    if (!day || !time) {
        return `${place}, at a time we'll tell you`;
    }

    return `${place}, ${formatTime(time)}${day === departsOn ? '' : ` on ${formatDay(day)}`}`;
}

interface ChoiceProps {
    pickups: Pickup[];
    /** What the booking has now. The package may have stopped offering it. */
    current?: Pickup | null;
    departsOn: string;
    value: string;
    onChange: (place: string) => void;
    error?: string;
    className?: string;
}

/** The places where a trip stops for its guests, or the meeting point. Nothing when it picks nobody up. */
export function PickupChoice({ pickups, current, departsOn, value, onChange, error, className = 'h-11' }: ChoiceProps) {
    const isGone = current && !pickups.some((pickup) => pickup.place === current.place);

    if (pickups.length === 0 && !isGone) {
        return null;
    }

    return (
        <Field
            id="pickup_place"
            label="Where should we pick you up?"
            hint="One place for everyone on the booking. Philippine time."
            error={error}
        >
            <select
                id="pickup_place"
                className={`${className} w-full rounded-md border border-input bg-transparent px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive`}
                aria-invalid={error ? true : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
            >
                <option value="">Nowhere, we come to the meeting point</option>
                {pickups.map((pickup) => (
                    <option key={pickup.place} value={pickup.place}>
                        {pickupText(pickup, departsOn)}
                    </option>
                ))}
                {isGone && <option value={current.place}>{current.place}, not offered any more</option>}
            </select>
        </Field>
    );
}

export interface PickupStops {
    stops: {
        pickup: Pickup;
        guests: number;
        parties: { reference: string; name: string | null; guests: number; contact_number: string | null }[];
    }[];
    coming_alone: number;
}

/** Who waits where, in the order of the drive. */
export function PickupList({
    pickups: { stops, coming_alone },
    departsOn,
}: {
    pickups: PickupStops;
    departsOn: string;
}) {
    return (
        <section aria-labelledby="pickups" className="grid gap-3">
            <h2 id="pickups" className="text-base font-semibold">
                Pick-up
            </h2>
            <ol className="divide-y rounded-lg border bg-card print:rounded-none print:border-x-0">
                {stops.map(({ pickup: { place, day, time }, guests, parties }) => (
                    <li
                        key={place}
                        className="grid break-inside-avoid gap-x-6 gap-y-1 px-4 py-3 sm:grid-cols-[7rem_1fr]"
                    >
                        <p className="font-semibold tabular-nums">
                            {time ? formatTime(time) : 'No time'}
                            {day && day !== departsOn && (
                                <span className="block text-sm font-normal">{formatDay(day)}</span>
                            )}
                        </p>
                        <div className="grid gap-1">
                            <p className="font-medium">
                                {place}, {plural(guests, 'guest')}
                            </p>
                            {!time && (
                                <p className="text-sm">
                                    The package doesn't offer this place any more. Agree on a time with them.
                                </p>
                            )}
                            <ul className="text-sm">
                                {parties.map(({ reference, name, guests, contact_number }) => (
                                    <li key={reference} className="py-1">
                                        {name ?? 'No name yet'}
                                        {guests > 1 && ` and ${guests - 1} more`}
                                        {contact_number && (
                                            <>
                                                {', '}
                                                <a
                                                    href={telLink(contact_number)}
                                                    className="whitespace-nowrap tabular-nums underline underline-offset-4"
                                                >
                                                    {contact_number}
                                                </a>
                                            </>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </div>
                    </li>
                ))}
            </ol>
            {coming_alone > 0 && <p className="text-sm">{plural(coming_alone, 'guest')} at the meeting point.</p>}
        </section>
    );
}
