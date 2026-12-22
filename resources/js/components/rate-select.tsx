import { Field } from '@/components/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatPesos, rateName } from '@/lib/format';
import type { Rate } from '@/types';

interface Props {
    rates: Rate[];
    value: string | null;
    onChange: (name: string | null) => void;
    error?: string;
}

/** The prices a booking was sold with. A select can't hold an empty value, so it uses each price's position. */
export function RateSelect({ rates, value, onChange, error }: Props) {
    const position = rates.findIndex((rate) => rate.name === value);

    return (
        <Field id="rate_name" label="Price" hint="The prices this booking was sold with." error={error}>
            <Select value={String(position)} onValueChange={(chosen) => onChange(rates[Number(chosen)].name)}>
                <SelectTrigger id="rate_name" className="w-full sm:max-w-64" aria-invalid={error ? true : undefined}>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {rates.map((rate, index) => (
                        <SelectItem key={rate.name} value={String(index)}>
                            {rateName(rate.name)}, {formatPesos(rate.price_centavos)}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </Field>
    );
}
