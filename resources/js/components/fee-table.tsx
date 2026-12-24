import { X } from 'lucide-react';
import { useState } from 'react';
import { FieldError } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { cn } from 'cn';
import { plural } from '@/lib/format';
import type { FeeStep } from '@/types';

interface Props {
    steps: FeeStep[];
    onChange: (steps: FeeStep[]) => void;
    error?: string;
}

/** The rows of cancellation fees. The last one is always the day of the trip. */
export function FeeTable({ steps, onChange, error }: Props) {
    // A row keeps its identity while its numbers change, so typing never moves the focus...
    const [keys, setKeys] = useState(() => steps.map(() => nextKey++));

    const change = (index: number, field: keyof FeeStep, text: string) =>
        onChange(
            steps.map((step, other) =>
                other === index ? { ...step, [field]: Number(text.replace(/\D/g, '')) } : step,
            ),
        );

    return (
        <fieldset className="grid gap-3">
            <legend className="mb-2 text-sm font-medium">Cancellation fees</legend>
            <p className="text-xs text-muted-foreground">
                A share of the price, counted in days before the trip from the day the guest asks.
            </p>
            <ul className="grid gap-3">
                {steps.map((step, index) => {
                    const isLast = index === steps.length - 1;

                    return (
                        <li key={keys[index]} className="flex min-h-9 flex-wrap items-center gap-2 text-sm">
                            {isLast ? (
                                <span>
                                    {steps.length > 1 ? 'Later than that, or a no-show:' : 'Any time, or a no-show:'}
                                </span>
                            ) : (
                                <>
                                    <Input
                                        inputMode="numeric"
                                        aria-label={`Row ${index + 1}: days before`}
                                        className="w-16 text-center tabular-nums"
                                        maxLength={3}
                                        value={step.days_before}
                                        onChange={(event) => change(index, 'days_before', event.target.value)}
                                    />
                                    <span>days before or more:</span>
                                </>
                            )}
                            <Input
                                inputMode="numeric"
                                aria-label={`Row ${index + 1}: fee in percent`}
                                className="w-16 text-center tabular-nums"
                                maxLength={3}
                                value={step.percent}
                                onChange={(event) => change(index, 'percent', event.target.value)}
                            />
                            <span>%</span>
                            {!isLast && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={`Remove row ${index + 1}`}
                                    onClick={() => {
                                        onChange(steps.filter((_, other) => other !== index));
                                        setKeys(keys.filter((_, other) => other !== index));
                                    }}
                                >
                                    <X />
                                </Button>
                            )}
                        </li>
                    );
                })}
            </ul>
            <FieldError message={error} />
            {steps.length < 8 && (
                <div>
                    <Button
                        type="button"
                        variant="outline"
                        onClick={() => {
                            onChange([{ days_before: (steps[0]?.days_before ?? 0) + 7, percent: 0 }, ...steps]);
                            setKeys([nextKey++, ...keys]);
                        }}
                    >
                        Add a row
                    </Button>
                </div>
            )}
        </fieldset>
    );
}

let nextKey = 0;

/** The first problem with the table or one of its rows. */
export function feeError(errors: Record<string, string | undefined>): string | undefined {
    return Object.entries(errors).find(([field]) => field.split('.')[0] === 'cancellation_fees')?.[1];
}

export function FeeList({ steps, className }: { steps: FeeStep[]; className?: string }) {
    return (
        <ul className={cn('grid gap-1 text-sm text-muted-foreground', className)}>
            {describeFees(steps).map((line) => (
                <li key={line}>{line}</li>
            ))}
        </ul>
    );
}

export function describeFees(steps: FeeStep[]): string[] {
    return steps.map(({ days_before, percent }, index) => {
        const above = steps[index - 1]?.days_before;
        const fee = percent === 0 ? 'no fee' : `${percent}% of the price`;

        if (days_before === 0) {
            return `${above === undefined ? 'Any time' : `Less than ${plural(above, 'day')} before`}, or a no-show: ${fee}`;
        }

        if (above === undefined) {
            return `${plural(days_before, 'day')} or more before: ${fee}`;
        }

        return `${days_before === above - 1 ? days_before : `${days_before} to ${above - 1}`} days before: ${fee}`;
    });
}
