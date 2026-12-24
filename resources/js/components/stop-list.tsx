import { ArrowUp, X } from 'lucide-react';
import { type KeyboardEvent, useId, useState } from 'react';
import { FieldError } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { findPlaces, loadPlaces, type Place, readPosition } from '@/lib/places';
import { STOPS_A_DAY } from '@/lib/route';
import type { Stop } from '@/types';

export type StopItem = Stop & { key: string };

interface Props {
    /** Two letters, such as PH. */
    country: string;
    /** The number of the day, from 1. */
    day: number;
    /** The number of the first stop on the map. */
    firstNumber: number;
    stops: StopItem[];
    onChange: (stops: StopItem[]) => void;
    withKey: (stop: Stop) => StopItem;
    errorOf: (field: string) => string | undefined;
}

/** The stops of one day. Each has its place on the map from the start, so none is ever half filled in. */
export function StopList({ country, day, firstNumber, stops, onChange, withKey, errorOf }: Props) {
    const [added, setAdded] = useState<string>();

    return (
        <div className="grid gap-3">
            {stops.length > 0 && (
                <ol className="grid gap-2" aria-label={`Stops of day ${day}`}>
                    {stops.map((stop, index) => {
                        const error = ['name', 'latitude', 'longitude']
                            .map((field) => errorOf(`stops.${index}.${field}`))
                            .find(Boolean);

                        return (
                            <li key={stop.key} className="grid gap-1">
                                <div className="flex items-center gap-2">
                                    <span className="grid h-6 min-w-6 place-items-center rounded-full bg-primary px-1.5 text-xs font-semibold text-primary-foreground tabular-nums">
                                        {firstNumber + index}
                                    </span>
                                    <Input
                                        aria-label={`Name of stop ${firstNumber + index}`}
                                        aria-invalid={error ? true : undefined}
                                        // A place from the list has its name, but a pasted position often has none...
                                        autoFocus={stop.key === added && stop.name === ''}
                                        placeholder="What guests call this place"
                                        required
                                        maxLength={80}
                                        value={stop.name}
                                        onChange={(event) =>
                                            onChange(
                                                stops.map((item) =>
                                                    item.key === stop.key
                                                        ? { ...item, name: event.target.value }
                                                        : item,
                                                ),
                                            )
                                        }
                                    />
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon-sm"
                                        disabled={index === 0}
                                        aria-label={`Move stop ${firstNumber + index} up`}
                                        onClick={() => {
                                            const others = stops.filter((item) => item.key !== stop.key);
                                            onChange([...others.slice(0, index - 1), stop, ...others.slice(index - 1)]);
                                        }}
                                    >
                                        <ArrowUp />
                                    </Button>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon-sm"
                                        aria-label={`Remove stop ${firstNumber + index}`}
                                        onClick={() => onChange(stops.filter((item) => item.key !== stop.key))}
                                    >
                                        <X />
                                    </Button>
                                </div>
                                <FieldError message={error} />
                            </li>
                        );
                    })}
                </ol>
            )}
            <FieldError message={errorOf('stops')} />
            {stops.length < STOPS_A_DAY ? (
                <PlaceSearch
                    key={country}
                    country={country}
                    day={day}
                    onFound={(stop) => {
                        const item = withKey(stop);
                        setAdded(item.key);
                        onChange([...stops, item]);
                    }}
                />
            ) : (
                <p className="text-xs text-muted-foreground">A day has up to {STOPS_A_DAY} stops.</p>
            )}
        </div>
    );
}

/** Finds a place by its name, or reads a position that was copied from Google Maps. */
function PlaceSearch({ country, day, onFound }: { country: string; day: number; onFound: (stop: Stop) => void }) {
    const id = useId();
    const [text, setText] = useState('');
    const [places, setPlaces] = useState<Place[]>([]);
    const [state, setState] = useState<'waiting' | 'ready' | 'failed'>('waiting');
    const [isOpen, setIsOpen] = useState(false);
    const [active, setActive] = useState(0);
    const position = readPosition(text, country);
    const problem = position && 'problem' in position ? position.problem : undefined;
    const matches = isOpen && !position ? findPlaces(places, text) : [];
    const isUnknown = isOpen && !position && state === 'ready' && text.trim().length > 2 && matches.length === 0;
    // Whoever leaves the field with text in it may think that the stop is on the map...
    const isLeft = !isOpen && text.trim() !== '';

    const load = () => {
        loadPlaces(country).then(
            (places) => {
                setPlaces(places);
                setState('ready');
            },
            () => setState('failed'),
        );
    };

    const add = ({ name, latitude, longitude }: Stop) => {
        onFound({ name, latitude, longitude });
        setText('');
        setActive(0);
        setIsOpen(false);
    };

    const onKeyDown = (event: KeyboardEvent) => {
        if (event.key === 'Enter') {
            // It chooses a place, and never saves the package...
            event.preventDefault();
            const match = position && !('problem' in position) ? position : matches[active];

            if (match) {
                add(match);
            }
        } else if (event.key === 'Escape') {
            setIsOpen(false);
        } else if (matches.length > 0 && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
            event.preventDefault();
            setActive((active + (event.key === 'ArrowDown' ? 1 : matches.length - 1)) % matches.length);
        }
    };

    return (
        <div className="grid content-start gap-2">
            <Label htmlFor={id}>Add a stop to day {day} (optional)</Label>
            <div className="relative">
                <Input
                    id={id}
                    role="combobox"
                    aria-expanded={matches.length > 0}
                    aria-controls={`${id}-places`}
                    aria-activedescendant={matches.length > 0 ? `${id}-${active}` : undefined}
                    aria-autocomplete="list"
                    aria-describedby={`${id}-hint`}
                    aria-invalid={problem || isUnknown || isLeft ? true : undefined}
                    autoComplete="off"
                    placeholder="A town, island or beach"
                    value={text}
                    onFocus={() => {
                        load();
                        setIsOpen(true);
                    }}
                    onBlur={() => setIsOpen(false)}
                    onKeyDown={onKeyDown}
                    onChange={(event) => {
                        const typed = event.target.value;
                        const found = readPosition(typed, country);

                        if (found && !('problem' in found) && isWhole(typed)) {
                            add(found);
                        } else {
                            setText(typed);
                            setActive(0);
                            setIsOpen(true);
                        }
                    }}
                />
                <ul
                    id={`${id}-places`}
                    role="listbox"
                    aria-label="Places"
                    hidden={matches.length === 0}
                    className="absolute inset-x-0 top-full z-20 mt-1 rounded-md border bg-popover p-1 text-popover-foreground shadow-md"
                >
                    {matches.map((place, index) => (
                        <li
                            key={place.label}
                            id={`${id}-${index}`}
                            role="option"
                            aria-selected={index === active}
                            className="cursor-pointer rounded-sm px-2 py-1.5 text-sm aria-selected:bg-accent"
                            // The field would close the list before the click...
                            onMouseDown={(event) => event.preventDefault()}
                            onMouseEnter={() => setActive(index)}
                            onClick={() => add(place)}
                        >
                            {place.label}
                        </li>
                    ))}
                </ul>
            </div>
            <p
                id={`${id}-hint`}
                aria-live="polite"
                className={problem || isLeft ? 'text-sm text-destructive' : 'text-xs text-muted-foreground'}
            >
                {problem ??
                    (isLeft
                        ? 'This stop is not added yet. Choose it from the list, or clear this field.'
                        : undefined) ??
                    (isUnknown
                        ? "We don't know that place. In Google Maps, right-click it (or hold it on a phone), copy the two numbers and paste them here."
                        : state === 'failed'
                          ? "The list of places didn't load. Check your connection, or paste a position from Google Maps."
                          : 'Choose it from the list, or paste its position from Google Maps. Guests see it on a map.')}
            </p>
        </div>
    );
}

/** Someone who types "9.74, 124" isn't done yet. A pasted link or a position with enough decimals is. */
const isWhole = (text: string) => /^\s*https?:/.test(text) || /\.\d{3,}[^\d.]+\d{3}\.\d{3,}/.test(text);
