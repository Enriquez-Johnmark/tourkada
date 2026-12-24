import { useId } from 'react';
import { CURRENCIES, chooseCurrency, guidePrice, useCurrency } from '@/lib/currency';
import { formatDay } from '@/lib/format';

/** What a price is in the currency that the guest chose. Nothing while they read pesos only. */
export function GuidePrice({ centavos, className }: { centavos: number; className?: string }) {
    const guide = guidePrice(centavos, useCurrency());

    return guide && <span className={className ?? 'text-muted-foreground tabular-nums'}>{guide}</span>;
}

/** The list of currencies, for the foot of each page and next to a price. */
export function CurrencyChoice() {
    const id = useId();
    const { currency } = useCurrency();

    return (
        <span className="inline-flex min-h-11 flex-wrap items-center gap-x-2">
            <label htmlFor={id}>Also show prices in</label>
            <select
                id={id}
                value={currency}
                onChange={(event) => chooseCurrency(event.target.value)}
                className="min-h-11 rounded-lg border border-input bg-transparent px-2 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
            >
                <option value="">Pesos only</option>
                {CURRENCIES.map(([code, name]) => (
                    <option key={code} value={code}>
                        {name}
                    </option>
                ))}
            </select>
        </span>
    );
}

/** Says what counts, wherever a guest sees a guide price before they pay. */
export function CurrencyNote() {
    const { currency, rates } = useCurrency();

    if (currency === '' || rates === undefined) {
        return null;
    }

    if (!rates?.per_peso[currency]) {
        return <>We have no rate for this currency today.</>;
    }

    return (
        <>
            You pay in pesos, and only the price in pesos counts. The rest is a guide, with the rate of the European
            Central Bank of {formatDay(rates.day)}.
        </>
    );
}
