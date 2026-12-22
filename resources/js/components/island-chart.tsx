import { useId } from 'react';
import { cn } from 'cn';

/** Turn a name into numbers from 0 to 1 that are always the same for that name. */
function numbersFrom(text: string) {
    let state = 2166136261;

    for (const letter of text) {
        state = Math.imul(state ^ letter.charCodeAt(0), 16777619);
    }

    return () => {
        state = Math.imul(state ^ (state >>> 15), 2246822507) ^ Math.imul(state ^ (state >>> 13), 3266489909);

        return (state >>> 0) / 4294967296;
    };
}

/** Lines in the water, and lines up the hills. */
const DEPTHS = 9;
const HEIGHTS = 2;
const POINTS = 40;

interface Island {
    x: number;
    y: number;
    size: number;
    waves: [height: number, start: number][];
}

/**
 * The line around an island at one depth: its shore at 0, rounder and wider in deeper water, and
 * smaller up the hills.
 */
function line({ x, y, size, waves }: Island, depth: number): string {
    const roundness = 1 + Math.max(depth, 0) * 0.22;
    const points = Array.from({ length: POINTS }, (_, index) => {
        const angle = (index / POINTS) * Math.PI * 2;
        const shape = waves.reduce(
            (sum, [height, start], wave) => sum + height * Math.sin(angle * (wave + 2) + start),
            1,
        );
        const reach =
            (depth < 0 ? size * (1 + depth * 0.3) : size) * (1 + (shape - 1) / roundness) +
            Math.max(depth, 0) * (13 + depth * 2.4);

        return [x + Math.cos(angle) * reach * 1.25, y + Math.sin(angle) * reach] as const;
    });
    const middle = (index: number) => {
        const [one, two] = [points[index % POINTS], points[(index + 1) % POINTS]];

        return one && two ? `${((one[0] + two[0]) / 2).toFixed(1)} ${((one[1] + two[1]) / 2).toFixed(1)}` : '';
    };

    return `M${middle(0)}${points
        .map((_, index) => points[(index + 1) % POINTS] ?? [0, 0])
        .map(([left, top], index) => `Q${left.toFixed(1)} ${top.toFixed(1)} ${middle(index + 1)}`)
        .join('')}Z`;
}

/** Lighter towards the shore, and land lighter still. */
function shade(depth: number): string {
    return `color-mix(in oklch, white ${depth > 0 ? (DEPTHS - depth) * 5 : 74 - depth * 7}%, var(--primary))`;
}

interface Props {
    /** The name of a tour, a post or the company. Each has islands of its own. */
    seed: string;
    /** Only the lines, to lie on the brand color. They fade towards the text on the left. */
    isOutline?: boolean;
    className?: string;
}

/**
 * Islands on a sea chart, in the company's color. It stands in for a photo until there is one, so it carries no
 * meaning and screen readers skip it.
 */
export function IslandChart({ seed, isOutline, className }: Props) {
    const fade = useId();
    const next = numbersFrom(seed);
    const islands: Island[] = [
        { x: 190 + next() * 120, y: 170 + next() * 110, size: 62 + next() * 26 },
        { x: 420 + next() * 110, y: 90 + next() * 90, size: 26 + next() * 20 },
        { x: 400 + next() * 130, y: 300 + next() * 80, size: 34 + next() * 26 },
    ].map((island) => ({
        ...island,
        waves: [0.2, 0.13, 0.09, 0.05].map((height) => [height * (0.5 + next()), next() * 6.28]),
    }));
    // The deepest water comes first, so islands that lie close share their outer lines...
    const depths = Array.from({ length: DEPTHS + HEIGHTS }, (_, index) => DEPTHS - 1 - index);

    return (
        <svg
            aria-hidden="true"
            className={cn('size-full', className)}
            viewBox="0 0 640 440"
            preserveAspectRatio="xMidYMid slice"
        >
            {isOutline && (
                <linearGradient id={fade} gradientUnits="userSpaceOnUse" x1="40" x2="320" y1="0" y2="0">
                    <stop stopColor="white" stopOpacity="0" />
                    <stop offset="1" stopColor="white" />
                </linearGradient>
            )}
            {!isOutline && <rect width="640" height="440" fill="var(--primary)" />}
            {depths.map((depth) => {
                const shapes = islands.map((island) => line(island, depth)).join('');

                // The fill covers the inner half of each line, so lines that meet become one...
                return (
                    <g key={depth}>
                        <path
                            d={shapes}
                            fill="none"
                            stroke={isOutline ? `url(#${fade})` : 'white'}
                            strokeOpacity={isOutline ? 0.42 - depth * 0.035 : 0.3}
                            strokeWidth={depth === 0 ? 3 : 2}
                        />
                        <path d={shapes} fill={isOutline ? 'var(--primary)' : shade(depth)} />
                    </g>
                );
            })}
        </svg>
    );
}
