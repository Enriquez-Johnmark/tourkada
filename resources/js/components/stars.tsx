import { useId } from 'react';
import { cn } from 'cn';

const star = 'M12 1.8l3.15 6.4 7.05 1.02-5.1 4.97 1.2 7.03L12 17.9l-6.3 3.32 1.2-7.03-5.1-4.97 7.05-1.02z';

/** A rating as five stars, filled as far as it goes. Read aloud as "4.7 of 5 stars". */
export function Stars({ rating, className }: { rating: number; className?: string }) {
    const id = useId();

    return (
        <svg
            role="img"
            aria-label={`${rating} of 5 stars`}
            viewBox="0 0 128 24"
            className={cn('h-5 w-auto shrink-0', className)}
        >
            <clipPath id={id}>
                {/* Each star is 24 wide with a gap of 2, so a part of a star keeps its share. */}
                <rect width={Math.floor(rating) * 26 + (rating % 1) * 24} height="24" />
            </clipPath>
            {[false, true].map((isFilled) => (
                <g
                    key={String(isFilled)}
                    clipPath={isFilled ? `url(#${id})` : undefined}
                    data-slot={isFilled ? 'stars' : undefined}
                    className={isFilled ? 'fill-current' : 'fill-foreground/15'}
                >
                    {[0, 1, 2, 3, 4].map((index) => (
                        <path key={index} d={star} transform={`translate(${index * 26} 0)`} />
                    ))}
                </g>
            ))}
        </svg>
    );
}

export function Star({ className }: { className?: string }) {
    return (
        <svg data-slot="stars" aria-hidden="true" viewBox="0 0 24 24" className={cn('size-5 fill-current', className)}>
            <path d={star} />
        </svg>
    );
}
