import { cn } from 'cn';
import { type CSSProperties, useEffect, useMemo, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import type { Stop } from '@/types';

interface Island {
    /** Pairs of longitude and latitude. */
    points: Float64Array;
    west: number;
    south: number;
    east: number;
    north: number;
}

interface Land {
    islands: Island[];
    /** Between countries. The Philippines has none. */
    borders: Island[];
    /** Where the country is. */
    frame: Bounds;
}

interface MapFile {
    steps: number;
    rings: number[][];
    borders?: number[][];
    frame?: number[];
}

const countries = import.meta.glob<MapFile>('../../maps/countries/*.json', { import: 'default' });
const PHILIPPINES: Bounds = { west: 116.8, south: 4.5, east: 126.7, north: 21.2 };
const loading = new Map<string, Promise<Land>>();
/** The same, for paper, which can't wait. */
const loaded = new Map<string, Land>();

/** Call this before printing a page with a map. */
export function loadLand(country: string): Promise<Land> {
    let land = loading.get(country);

    if (!land) {
        const file =
            country === 'PH'
                ? import('../../maps/philippines.json').then(({ default: file }): MapFile => file)
                : countries[`../../maps/countries/${country}.json`]?.();
        land = Promise.resolve(file ?? { steps: 1, rings: [] }).then(({ steps, rings, borders = [], frame }) => {
            const [west, south, east, north] = frame ?? [];
            const land = {
                islands: rings.map(island(steps)),
                borders: borders.map(island(steps)),
                frame:
                    west !== undefined && south !== undefined && east !== undefined && north !== undefined
                        ? { west, south, east, north }
                        : PHILIPPINES,
            };
            loaded.set(country, land);

            return land;
        });
        land.catch(() => loading.delete(country));
        loading.set(country, land);
    }

    return land;
}

/** Each ring in the file is a point, and then the steps from one point to the next. */
const island = (steps: number) => (ring: number[]) => {
    const points = new Float64Array(ring.length);
    const box = { west: Infinity, south: Infinity, east: -Infinity, north: -Infinity };
    let [x, y] = [0, 0];

    for (let index = 0; index < ring.length; index += 2) {
        x += ring[index]!;
        y += ring[index + 1]!;
        points[index] = x / steps;
        points[index + 1] = y / steps;
        box.west = Math.min(box.west, x / steps);
        box.east = Math.max(box.east, x / steps);
        box.south = Math.min(box.south, y / steps);
        box.north = Math.max(box.north, y / steps);
    }

    return { points, ...box };
};

interface View {
    width: number;
    height: number;
    west: number;
    north: number;
    /** Pixels for one degree. A degree to the east is shorter than one to the north. */
    acrossDegree: number;
    downDegree: number;
}

interface Bounds {
    west: number;
    south: number;
    east: number;
    north: number;
}

/** About 11 km, so a trip around one town still shows the coast near it. */
const CLOSEST = 0.1;

function fit(bounds: Bounds, width: number, height: number, padding: [across: number, down: number]): View {
    const middle = (bounds.south + bounds.north) / 2;
    const shrink = Math.cos((middle * Math.PI) / 180);
    const across = Math.max((bounds.east - bounds.west) * shrink, CLOSEST);
    const down = Math.max(bounds.north - bounds.south, CLOSEST);
    const downDegree = Math.min((width - padding[0] * 2) / across, (height - padding[1] * 2) / down);
    const acrossDegree = downDegree * shrink;

    return {
        width,
        height,
        acrossDegree,
        downDegree,
        west: (bounds.west + bounds.east) / 2 - width / 2 / acrossDegree,
        north: middle + height / 2 / downDegree,
    };
}

function draw(islands: Island[], view: View, end = 'Z'): string {
    const { width, height, west, north, acrossDegree, downDegree } = view;
    const east = west + width / acrossDegree;
    const south = north - height / downDegree;
    let path = '';

    for (const island of islands) {
        const isSeen = island.west < east && island.east > west && island.south < north && island.north > south;

        if (!isSeen || Math.max(island.east - island.west, island.north - island.south) * downDegree < 1) {
            continue;
        }

        let [lastX, lastY] = [Infinity, Infinity];

        for (let index = 0; index < island.points.length; index += 2) {
            const x = (island.points[index]! - west) * acrossDegree;
            const y = (north - island.points[index + 1]!) * downDegree;

            // Nobody sees a step of less than a pixel, and the map of the whole country has thousands...
            if (Math.abs(x - lastX) + Math.abs(y - lastY) > 0.8) {
                path += `${index === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)}`;
                [lastX, lastY] = [x, y];
            }
        }

        path += end;
    }

    return path;
}

interface Dot {
    x: number;
    y: number;
    numbers: number[];
    names: string[];
}

const DOT = 28;
/** The width of the map on paper, in pixels. It fits A4 and Letter. */
const ON_PAPER = 624;

/** Stops that lie too close to tell apart share a dot. */
function dotsOf(stops: Stop[], view: View): { dots: Dot[]; line: string; along: Box[] } {
    const along: Box[] = [];
    const dots: Dot[] = [];
    const visited = stops.map((stop, index) => {
        const x = (stop.longitude - view.west) * view.acrossDegree;
        const y = (view.north - stop.latitude) * view.downDegree;
        const own = { left: x - DOT / 4, top: y - DOT / 4, width: DOT / 2, height: DOT / 2 };
        let dot = dots.find((dot) => meet(dotBox(dot), own));

        if (!dot) {
            dot = { x, y, numbers: [], names: [] };
            dots.push(dot);
        }

        dot.numbers.push(index + 1);

        if (!dot.names.includes(stop.name)) {
            dot.names.push(stop.name);
        }

        return dot;
    });
    // Each way bends to its right, so the way back doesn't cover the way there...
    const line = visited
        .slice(1)
        .map((to, index) => {
            const from = visited[index]!;
            const [across, down] = [to.x - from.x, to.y - from.y];
            const bend = [(from.x + to.x) / 2 - down * 0.14, (from.y + to.y) / 2 + across * 0.14];

            if (from === to) {
                return '';
            }

            for (let part = 0.1; part < 1; part += 0.1) {
                const [start, turn, end] = [(1 - part) ** 2, 2 * part * (1 - part), part ** 2];
                along.push({
                    left: from.x * start + bend[0]! * turn + to.x * end,
                    top: from.y * start + bend[1]! * turn + to.y * end,
                    width: 1,
                    height: 1,
                });
            }

            return `M${from.x.toFixed(1)} ${from.y.toFixed(1)}Q${bend[0]!.toFixed(1)} ${bend[1]!.toFixed(1)} ${to.x.toFixed(1)} ${to.y.toFixed(1)}`;
        })
        .join('');

    return { dots, line, along };
}

interface Box {
    left: number;
    top: number;
    width: number;
    height: number;
}

const meet = (one: Box, other: Box) =>
    one.left < other.left + other.width &&
    other.left < one.left + one.width &&
    one.top < other.top + other.height &&
    other.top < one.top + one.height;

/** "2–5" for stops that follow each other, and "1 · 4" for a place the trip comes back to. */
function numbersOf({ numbers }: Dot): string {
    const [first, last] = [numbers[0]!, numbers[numbers.length - 1]!];

    return numbers.length > 1 && last - first === numbers.length - 1 ? `${first}–${last}` : numbers.join(' · ');
}

const dotBox = (dot: Dot): Box => {
    const { x, y } = dot;
    const width = DOT + (numbersOf(dot).length > 2 ? numbersOf(dot).replaceAll(' ', '').length * 5 : 0);

    return { left: x - width / 2, top: y - DOT / 2, width, height: DOT };
};

/** Where the names fit. One without room is left out, because the days below the map name every stop. */
function placeNames(dots: Dot[], view: View, taken: Box[], along: Box[]): (Box & { names: string[] })[] {
    const boxes = [...taken, ...dots.map(dotBox)];

    return dots.flatMap((dot) => {
        const { names } = dot;
        const [width, height] = [Math.max(...names.map((name) => name.length)) * 7.7 + 10, 4 + names.length * 18];
        const own = dotBox(dot);
        const middle = dot.y - height / 2;
        const free = [
            { left: own.left + own.width + 2, top: middle },
            { left: own.left - width - 2, top: middle },
            { left: dot.x - width / 2, top: own.top + DOT + 1 },
            { left: dot.x - width / 2, top: own.top - height - 1 },
        ]
            .map((place) => ({ ...place, width, height, names }))
            .filter(
                (box) =>
                    box.left > 4 &&
                    box.left + width < view.width - 4 &&
                    box.top > 4 &&
                    box.top + height < view.height - 4 &&
                    !boxes.some((other) => meet(other, box)),
            );
        const found = free.find((box) => !along.some((point) => meet(point, box))) ?? free[0];

        if (!found) {
            return [];
        }

        boxes.push(found);

        return [found];
    });
}

/** The corner for the small picture of the country, away from every stop. */
function freeCorner(dots: Dot[], view: View, { west, south, east, north }: Bounds): Box | undefined {
    const shape = ((east - west) * Math.cos(((south + north) * Math.PI) / 360)) / (north - south);
    const longest = view.width < 480 ? 104 : 136;
    const width = Math.round(longest * Math.min(shape, 1));
    const height = Math.round(longest / Math.max(shape, 1));
    const [right, bottom] = [view.width - width - 12, view.height - height - 12];

    return [
        [right, 12],
        [right, bottom],
        [12, bottom],
        [12, 12],
    ]
        .map(([left, top]) => ({ left: left!, top: top!, width, height }))
        .find(({ left, top }) => {
            const wide = { left: left - 8, top: top - 8, width: width + 16, height: height + 16 };

            return !dots.some((dot) => meet(dotBox(dot), wide));
        });
}

const mix = (white: number) => `color-mix(in oklch, white ${white}%, var(--primary))`;

/** Whether the stops are worth a map: one place alone isn't a route. */
export function hasRoute(stops: Stop[]): boolean {
    return stops.some(
        ({ latitude, longitude }) => latitude !== stops[0]?.latitude || longitude !== stops[0]?.longitude,
    );
}

interface Props {
    /** Two letters, such as PH. */
    country: string;
    stops: Stop[];
    /** For a trip of one day. */
    isLow?: boolean;
}

/** The way of a trip on a drawn map: the real coast, a number at each stop and a line that joins them in order. */
export function RouteMap({ country, stops, isLow }: Props) {
    const frame = useRef<HTMLDivElement>(null);
    const [size, setSize] = useState<[width: number, height: number] | null>(null);
    const [land, setLand] = useState<Land | null>(null);

    useEffect(() => {
        const element = frame.current!;
        const resized = new ResizeObserver(() => setSize([element.clientWidth, element.clientHeight]));
        // Most visitors look at the photos first, so the coast comes when the map is near...
        const near = new IntersectionObserver(
            ([entry]) => {
                if (entry?.isIntersecting) {
                    near.disconnect();
                    // ...and without it the stops still show.
                    loadLand(country).then(setLand, () => undefined);
                }
            },
            { rootMargin: '600px' },
        );
        // Paper is narrower than most screens, so the map is drawn again for it...
        const print = () =>
            flushSync(() => {
                setSize([ON_PAPER, ON_PAPER / (isLow ? 2 : 1.5)]);
                setLand(loaded.get(country) ?? null);
            });
        const printed = () => setSize([element.clientWidth, element.clientHeight]);
        resized.observe(element);
        near.observe(element);
        window.addEventListener('beforeprint', print);
        window.addEventListener('afterprint', printed);

        return () => {
            resized.disconnect();
            near.disconnect();
            window.removeEventListener('beforeprint', print);
            window.removeEventListener('afterprint', printed);
        };
    }, [country, isLow]);

    const names = stops.map(({ name }) => name);

    return (
        <figure className={cn('grid gap-2', !land?.islands.length && 'print:hidden')}>
            <div
                ref={frame}
                role="img"
                aria-label={`Map of the route: ${names.join(', then ')}`}
                className={cn(
                    'relative overflow-hidden rounded-3xl [print-color-adjust:exact] print:w-(--on-paper)',
                    isLow
                        ? 'aspect-[4/3] sm:aspect-[2/1] print:aspect-[2/1]'
                        : 'aspect-square sm:aspect-[3/2] print:aspect-[3/2]',
                )}
                style={{ backgroundColor: mix(80), '--on-paper': `${ON_PAPER}px` } as CSSProperties}
            >
                {size && <Drawing stops={stops} land={land} width={size[0]} height={size[1]} />}
            </div>
            <figcaption className="text-sm text-muted-foreground">
                A drawing of the route, not for finding your way. Coast and borders: GSHHG. Places: GeoNames.
            </figcaption>
        </figure>
    );
}

function Drawing({ stops, land, width, height }: { stops: Stop[]; land: Land | null; width: number; height: number }) {
    const { view, dots, line, corner, labels } = useMemo(() => {
        const bounds = {
            west: Math.min(...stops.map(({ longitude }) => longitude)),
            east: Math.max(...stops.map(({ longitude }) => longitude)),
            south: Math.min(...stops.map(({ latitude }) => latitude)),
            north: Math.max(...stops.map(({ latitude }) => latitude)),
        };
        const view = fit(bounds, width, height, [Math.min(width * 0.2, 130), Math.min(height * 0.16, 60)]);
        const { dots, line, along } = dotsOf(stops, view);
        const frame = land?.frame;
        // Where the trip is in the country says little when the trip is most of it...
        const isSmall =
            frame &&
            width / view.acrossDegree < frame.east - frame.west &&
            height / view.downDegree < frame.north - frame.south;
        const corner = isSmall && land.islands.length > 0 ? freeCorner(dots, view, frame) : undefined;

        return { view, dots, line, corner, labels: placeNames(dots, view, corner ? [corner] : [], along) };
    }, [stops, land, width, height]);
    const coast = useMemo(() => draw(land?.islands ?? [], view), [land, view]);
    const borders = useMemo(() => draw(land?.borders ?? [], view, ''), [land, view]);

    return (
        <>
            <svg className="absolute inset-0 size-full" viewBox={`0 0 ${width} ${height}`} fillRule="evenodd">
                {[44, 28, 13].map((reach, index) => (
                    <path
                        key={reach}
                        d={coast}
                        fill="none"
                        stroke={mix(77 - index * 4)}
                        strokeWidth={reach}
                        strokeLinejoin="round"
                    />
                ))}
                <path d={coast} fill={mix(97)} stroke={mix(50)} strokeWidth="1" strokeLinejoin="round" />
                <path d={borders} fill="none" stroke={mix(50)} strokeWidth="1.5" strokeDasharray="6 4" />
                <path
                    d={line}
                    fill="none"
                    stroke="var(--primary)"
                    strokeWidth="3"
                    strokeLinecap="round"
                    strokeDasharray="0.1 7"
                />
            </svg>
            {corner && land && <Country land={land} view={view} box={corner} />}
            {labels.map(({ names, left, top, width, height }) => (
                <span
                    key={names.join()}
                    className="absolute grid place-content-center text-center text-sm leading-[1.125rem] font-semibold whitespace-nowrap [paint-order:stroke] "
                    style={{ left, top, width, height, WebkitTextStroke: `4px ${mix(97)}` }}
                >
                    {names.map((name) => (
                        <span key={name}>{name}</span>
                    ))}
                </span>
            ))}
            {dots.map((dot) => (
                <span
                    key={dot.numbers.join()}
                    className="absolute grid place-items-center rounded-full border-2 border-white bg-primary text-sm leading-none font-bold text-white tabular-nums"
                    style={dotBox(dot)}
                >
                    {numbersOf(dot)}
                </span>
            ))}
        </>
    );
}

/** Where in the country the map is, for guests who have never been there. */
function Country({ land, view, box }: { land: Land; view: View; box: Box }) {
    const country = useMemo(() => fit(land.frame, box.width, box.height, [4, 4]), [land, box.width, box.height]);
    const coast = useMemo(() => draw(land.islands, country), [land, country]);
    const [width, height] = [
        Math.max((view.width / view.acrossDegree) * country.acrossDegree, 9),
        Math.max((view.height / view.downDegree) * country.downDegree, 9),
    ];
    const x = (view.west + view.width / 2 / view.acrossDegree - country.west) * country.acrossDegree;
    const y = (country.north - view.north + view.height / 2 / view.downDegree) * country.downDegree;

    return (
        <svg
            className="absolute rounded-2xl ring-4 ring-white"
            style={{ ...box, backgroundColor: mix(86) }}
            viewBox={`0 0 ${box.width} ${box.height}`}
        >
            <path d={coast} fill={mix(45)} />
            <rect
                x={x - width / 2}
                y={y - height / 2}
                width={width}
                height={height}
                rx="2"
                fill="none"
                stroke="var(--primary)"
                strokeWidth="2"
            />
        </svg>
    );
}
