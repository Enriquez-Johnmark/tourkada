import { Field } from '@/components/field';
import { MoneyInput } from '@/components/money-input';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { Discount } from '@/types';

export interface DiscountData {
    discount_kind: Discount['kind'] | 'none';
    discount_percent: string;
    discount_centavos: number | null;
}

interface Props {
    data: DiscountData;
    onChange: (changes: Partial<DiscountData>) => void;
    errors: Record<string, string | undefined>;
    canBeNone?: boolean;
}

const kinds = [
    { value: 'none', label: 'No discount' },
    { value: 'percent', label: 'A percentage of the price' },
    { value: 'fixed', label: 'An amount for each guest' },
];

export function discountData(discount: Discount | null, empty: DiscountData['discount_kind']): DiscountData {
    return {
        discount_kind: discount?.kind ?? empty,
        discount_percent: discount?.kind === 'percent' ? String(discount.amount) : '',
        discount_centavos: discount?.kind === 'fixed' ? discount.amount : null,
    };
}

/** What the server expects: only the number that belongs to the chosen kind. */
export function discountToSend({ discount_kind, discount_percent, discount_centavos }: DiscountData) {
    return {
        discount_kind: discount_kind === 'none' ? null : discount_kind,
        discount_percent: discount_kind === 'percent' ? discount_percent : null,
        discount_centavos: discount_kind === 'fixed' ? discount_centavos : null,
    };
}

export function DiscountFields({ data, onChange, errors, canBeNone }: Props) {
    return (
        <>
            <Field id="discount_kind" label="Discount" error={errors.discount_kind}>
                <Select
                    value={data.discount_kind}
                    onValueChange={(kind) => onChange({ discount_kind: kind as DiscountData['discount_kind'] })}
                >
                    <SelectTrigger id="discount_kind" className="w-full sm:max-w-64">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        {kinds
                            .filter((kind) => canBeNone || kind.value !== 'none')
                            .map((kind) => (
                                <SelectItem key={kind.value} value={kind.value}>
                                    {kind.label}
                                </SelectItem>
                            ))}
                    </SelectContent>
                </Select>
            </Field>
            {data.discount_kind === 'percent' && (
                <Field id="discount_percent" label="Percentage" error={errors.discount_percent}>
                    <Input
                        id="discount_percent"
                        type="number"
                        min={1}
                        max={100}
                        required
                        className="tabular-nums sm:max-w-32"
                        aria-invalid={errors.discount_percent ? true : undefined}
                        value={data.discount_percent}
                        onChange={(event) => onChange({ discount_percent: event.target.value })}
                    />
                </Field>
            )}
            {data.discount_kind === 'fixed' && (
                <Field id="discount_centavos" label="Amount for each guest" error={errors.discount_centavos}>
                    <div className="sm:max-w-48">
                        <MoneyInput
                            id="discount_centavos"
                            required
                            aria-invalid={errors.discount_centavos ? true : undefined}
                            centavos={data.discount_centavos}
                            onCentavosChange={(amount) => onChange({ discount_centavos: amount })}
                        />
                    </div>
                </Field>
            )}
        </>
    );
}
