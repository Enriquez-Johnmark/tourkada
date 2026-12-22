import { useId } from 'react';

const strands = ['var(--strand-warp)', 'var(--strand-weft)', 'var(--strand-straw)', 'var(--strand-accent)'];

/** Turn a tour's name into numbers that are always the same for that name. */
function numbersFrom(text: string) {
    let state = 2166136261;

    for (const letter of text) {
        state = Math.imul(state ^ letter.charCodeAt(0), 16777619);
    }

    return (limit: number) => {
        state = Math.imul(state ^ (state >>> 15), 2246822507) ^ Math.imul(state ^ (state >>> 13), 3266489909);

        return (state >>> 0) % limit;
    };
}

/**
 * A mat with a pattern of its own for each name. It stands in for a photo until the company adds one, so it carries no
 * meaning and screen readers skip it.
 */
export function Weave({ seed, className }: { seed: string; className?: string }) {
    // React's IDs may contain characters that end a url() early...
    const id = useId().replace(/\W/g, '');
    const next = numbersFrom(seed);
    const size = 12;
    const cell = 13;
    const step = 1 + next(3);
    const stripe = 2 + next(3);
    const second = 1 + next(3);
    const across = Array.from({ length: size }, (_, index) => (index % (stripe * 2) < stripe ? second : 0));
    const down = Array.from({ length: size }, (_, index) => (index % 6 < 2 ? 2 : index % 6 < 4 ? 0 : second));
    const cells = strands.map((): string[] => []);

    for (let row = 0; row < size; row++) {
        for (let column = 0; column < size; column++) {
            // A strand goes over two and under two, one place further in each row, which draws the diagonal steps...
            const isOver = (column + row * step) % 4 < 2;
            const strand = isOver ? across[row] : down[column];
            const [x, y] = [column * cell, row * cell];
            cells[strand ?? 0]?.push(
                isOver
                    ? `M${x} ${y + 1}h${cell}v${cell - 2}h-${cell}z`
                    : `M${x + 1} ${y}h${cell - 2}v${cell}h-${cell - 2}z`,
            );
        }
    }

    return (
        <svg aria-hidden="true" className={className} width="100%" height="100%" preserveAspectRatio="none">
            <defs>
                <pattern id={id} width={size * cell} height={size * cell} patternUnits="userSpaceOnUse">
                    <rect width={size * cell} height={size * cell} fill="var(--brand-deep)" />
                    {strands.map((color, index) => (
                        <path key={color} d={cells[index]?.join('')} fill={color} />
                    ))}
                </pattern>
            </defs>
            <rect width="100%" height="100%" fill={`url(#${id})`} />
        </svg>
    );
}

const rows = 15;
const columns = 13;
const strandSize = 40;

/** The half-finished mat at the top of the site. Its loose ends point at the question the page asks. */
export function LooseMat({ className }: { className?: string }) {
    const width = columns * strandSize;
    const height = rows * strandSize;
    const loose = [2, 5, 1, 4, 0, 3, 6, 2, 4, 1, 5, 0, 3, 1, 4];
    const colors = [2, 1, 1, 2, 3, 1, 2, 2, 1, 3, 1, 2, 1, 1, 2];
    const downColors = [0, 0, 2, 0, 0, 1, 0, 0, 3, 0, 0, 2, 0];

    return (
        <svg
            aria-hidden="true"
            className={className}
            viewBox={`0 0 ${width} ${height}`}
            preserveAspectRatio="xMaxYMid slice"
        >
            {downColors.map((color, column) =>
                column < 4 ? null : (
                    <rect
                        // The order never changes...
                        key={column}
                        x={column * strandSize + 2}
                        y={0}
                        width={strandSize - 4}
                        height={height}
                        fill={strands[color]}
                    />
                ),
            )}
            {colors.map((color, row) => {
                const start = (loose[row] ?? 0) * strandSize * 0.6;
                const over: string[] = [
                    `M${start} ${row * strandSize + 2}H${4 * strandSize}v${strandSize - 4}H${start}z`,
                ];

                for (let column = 4; column < columns; column++) {
                    if ((column + row) % 4 < 2) {
                        over.push(
                            `M${column * strandSize} ${row * strandSize + 2}h${strandSize}v${strandSize - 4}h-${strandSize}z`,
                        );
                    }
                }

                return (
                    <path
                        key={row}
                        className="strand"
                        style={
                            {
                                '--from': `${row % 2 ? -1 : 1}00%`,
                                animationDelay: `${row * 35}ms`,
                            } as React.CSSProperties
                        }
                        d={over.join('')}
                        fill={strands[color]}
                    />
                );
            })}
        </svg>
    );
}
