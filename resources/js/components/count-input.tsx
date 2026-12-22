import { Minus, Plus } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface Props {
    id: string;
    /** What is counted, for the buttons' names. */
    name: string;
    value: number;
    onChange: (value: number) => void;
    invalid?: boolean;
}

export function CountInput({ id, name, value, onChange, invalid }: Props) {
    return (
        <div className="flex items-center gap-1">
            <Button
                type="button"
                variant="outline"
                size="icon"
                className="size-11"
                aria-label={`One fewer: ${name}`}
                disabled={value <= 0}
                onClick={() => onChange(value - 1)}
            >
                <Minus />
            </Button>
            <Input
                id={id}
                inputMode="numeric"
                className="h-11 w-14 text-center tabular-nums"
                aria-invalid={invalid ? true : undefined}
                value={value}
                onChange={(event) => onChange(Math.min(Number(event.target.value.replace(/\D/g, '')), 1000))}
            />
            <Button
                type="button"
                variant="outline"
                size="icon"
                className="size-11"
                aria-label={`One more: ${name}`}
                onClick={() => onChange(value + 1)}
            >
                <Plus />
            </Button>
        </div>
    );
}
