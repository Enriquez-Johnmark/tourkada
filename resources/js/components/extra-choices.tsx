import type { ReactNode } from 'react';
import { FieldError } from '@/components/field';
import { formatPesos } from '@/lib/format';
import type { Extra, Guest } from '@/types';

interface Props {
    legend: ReactNode;
    extras: Extra[];
    /** The names of the chosen ones. */
    chosen: string[];
    onChange: (chosen: string[]) => void;
    error?: string;
}

/** Things to add to a trip for a price. Shows nothing when there are none. */
export function ExtraChoices({ legend, extras, chosen, onChange, error }: Props) {
    if (extras.length === 0) {
        return null;
    }

    return (
        <fieldset className="grid min-w-0 gap-2">
            <legend className="contents">
                <span className="text-sm font-medium">{legend}</span>
            </legend>
            <ul className="divide-y rounded-xl border bg-card">
                {extras.map(({ name, price_centavos, per }) => (
                    <li key={name}>
                        <label className="flex min-h-12 items-center gap-3 px-4 py-2 text-base">
                            <input
                                type="checkbox"
                                className="size-5 shrink-0 accent-primary"
                                checked={chosen.includes(name)}
                                onChange={(event) =>
                                    onChange(
                                        event.target.checked
                                            ? [...chosen, name]
                                            : chosen.filter((other) => other !== name),
                                    )
                                }
                            />
                            <span className="min-w-0 flex-1 break-words">{name}</span>
                            <span className="shrink-0 text-right tabular-nums">
                                {formatPesos(price_centavos)}
                                {per === 'booking' && (
                                    <span className="block text-sm text-muted-foreground">for everyone</span>
                                )}
                            </span>
                        </label>
                    </li>
                ))}
            </ul>
            <FieldError message={error} />
        </fieldset>
    );
}

/** What the chosen extras cost together. */
export function priceOfExtras(extras: Extra[], chosen: string[]): number {
    return extras
        .filter((extra) => chosen.includes(extra.name))
        .reduce((sum, { price_centavos }) => sum + price_centavos, 0);
}

/** A guest's price after the discount, with their extras. */
export function payable(guest: Pick<Guest, 'price_centavos' | 'discount_centavos' | 'extras'>): number {
    return guest.extras.reduce(
        (sum, extra) => sum + extra.price_centavos,
        guest.price_centavos - guest.discount_centavos,
    );
}

/** One line for each guest who added something, such as "Kayak ₱500.00". */
export function ExtrasLine({ extras }: { extras: Extra[] }) {
    return extras.length > 0 ? (
        <p className="break-words tabular-nums">
            With {extras.map(({ name, price_centavos }) => `${name} ${formatPesos(price_centavos)}`).join(', ')}
        </p>
    ) : null;
}
