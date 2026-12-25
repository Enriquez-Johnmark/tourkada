import { cn } from 'cn';
import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';

/** Whose name goes on an invoice. */
export interface Buyer {
    name: string;
    address: string;
    tax_number: string | null;
}

interface Props {
    buyer: { name: string; address: string; tax_number: string };
    onChange: (changes: Partial<Props['buyer']>) => void;
    errors: Record<string, string | undefined>;
    /** For the booking site, where controls are larger. */
    isLarge?: boolean;
}

/** What a form starts with. */
export const typedBuyer = (buyer: Buyer | null) => ({
    name: buyer?.name ?? '',
    address: buyer?.address ?? '',
    tax_number: buyer?.tax_number ?? '',
});

export function BuyerFields({ buyer, onChange, errors, isLarge = false }: Props) {
    const size = isLarge ? 'h-11 text-base' : undefined;

    return (
        <>
            <Field
                id="buyer_name"
                label="Name on the invoice"
                hint="A company's full registered name, or a person's."
                error={errors['buyer.name']}
            >
                <Input
                    id="buyer_name"
                    className={size}
                    required
                    maxLength={200}
                    autoComplete="off"
                    aria-invalid={errors['buyer.name'] ? true : undefined}
                    value={buyer.name}
                    onChange={(event) => onChange({ name: event.target.value })}
                />
            </Field>
            <Field id="buyer_address" label="Address" error={errors['buyer.address']}>
                <Textarea
                    id="buyer_address"
                    className={isLarge ? 'text-base' : undefined}
                    rows={2}
                    required
                    maxLength={500}
                    autoComplete="off"
                    aria-invalid={errors['buyer.address'] ? true : undefined}
                    value={buyer.address}
                    onChange={(event) => onChange({ address: event.target.value })}
                />
            </Field>
            <Field
                id="buyer_tax_number"
                label="TIN, or tax number abroad (optional)"
                hint="A company that claims the tax needs it on the invoice."
                error={errors['buyer.tax_number']}
            >
                <Input
                    id="buyer_tax_number"
                    className={cn(size, 'max-w-72 tabular-nums')}
                    maxLength={40}
                    autoComplete="off"
                    aria-invalid={errors['buyer.tax_number'] ? true : undefined}
                    value={buyer.tax_number}
                    onChange={(event) => onChange({ tax_number: event.target.value })}
                />
            </Field>
        </>
    );
}
