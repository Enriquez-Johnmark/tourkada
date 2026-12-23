import { cn } from 'cn';
import { type ComponentProps, useState } from 'react';
import { Input } from '@/components/ui/input';
import { parsePesos } from '@/lib/format';

interface Props extends Omit<ComponentProps<typeof Input>, 'value' | 'onChange' | 'type'> {
    centavos: number | null;
    onCentavosChange: (centavos: number | null) => void;
}

export function MoneyInput({ centavos, onCentavosChange, className, ...props }: Props) {
    const [text, setText] = useState(centavos === null ? '' : (centavos / 100).toFixed(2));

    return (
        <div className="relative">
            <span aria-hidden className="absolute inset-y-0 left-3 flex items-center text-sm text-muted-foreground">
                ₱
            </span>
            <Input
                {...props}
                inputMode="decimal"
                className={cn('pl-7 tabular-nums', className)}
                value={text}
                onChange={(event) => {
                    setText(event.target.value);
                    onCentavosChange(parsePesos(event.target.value));
                }}
                onBlur={() => {
                    const amount = parsePesos(text);

                    if (amount !== null) {
                        setText((amount / 100).toFixed(2));
                    }
                }}
            />
        </div>
    );
}
