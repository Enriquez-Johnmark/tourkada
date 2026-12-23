import { cn } from 'cn';
import { type ActivityLevel, activityLevels, describeActivity } from '@/lib/activity';

/** Five bars that grow, filled up to the level. The words beside it say the same. */
export function ActivityMeter({ level, className }: { level: ActivityLevel; className?: string }) {
    const { step } = describeActivity(level);

    return (
        <svg aria-hidden="true" viewBox="0 0 28 20" className={cn('h-5 w-auto shrink-0 text-primary', className)}>
            {activityLevels.map(({ id }, index) => (
                <rect
                    key={id}
                    x={index * 6}
                    y={12 - index * 3}
                    width="4"
                    height={8 + index * 3}
                    rx="1"
                    className={index < step ? 'fill-current' : 'fill-foreground/15'}
                />
            ))}
        </svg>
    );
}

/** The level in a few words, for a list. */
export function ShortActivity({ level }: { level: ActivityLevel }) {
    const { name, step } = describeActivity(level);

    return (
        <span className="inline-flex items-center gap-2">
            <ActivityMeter level={level} />
            <span>
                Activity: {name.toLowerCase()}
                <span className="sr-only">, {step} of 5</span>
            </span>
        </span>
    );
}
