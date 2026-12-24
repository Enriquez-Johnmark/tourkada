import { formatPrice, plural } from '@/lib/format';
import type { LocalFee } from '@/types';

/** What each guest pays to a government or a port. Guests read it before they book. */
export function LocalFees({ fees }: { fees: LocalFee[] }) {
    if (fees.length === 0) {
        return null;
    }

    return (
        <section aria-labelledby="local-fees" className="grid max-w-2xl gap-4">
            <h2 id="local-fees" className="text-2xl font-bold tracking-tight">
                Government and port fees
            </h2>
            <ul className="divide-y border-y text-lg">
                {fees.map((fee) => (
                    <li key={fee.name} className="flex flex-wrap items-baseline justify-between gap-x-6 py-3">
                        <span>{fee.name}</span>
                        <span>
                            {fee.paid === 'in_price'
                                ? 'In the price'
                                : `${formatPrice(fee.price_centavos)} each, on the day`}
                        </span>
                    </li>
                ))}
            </ul>
        </section>
    );
}

/** What this group still pays on the day, to someone else. */
export function FeesOnTheDay({ fees, guests }: { fees: LocalFee[]; guests: number }) {
    const later = fees.filter((fee) => fee.paid === 'on_the_day');

    if (later.length === 0 || guests === 0) {
        return null;
    }

    const each = later.reduce((sum, fee) => sum + fee.price_centavos, 0);

    return (
        <p className="max-w-prose">
            <strong className="font-medium">On the day, bring {formatPrice(each * guests)}</strong> for{' '}
            {plural(guests, 'guest')}: {later.map((fee) => `${fee.name} ${formatPrice(fee.price_centavos)}`).join(', ')}
            {guests > 1 ? ' each' : ''}. It goes to the government or the port, not to us.
        </p>
    );
}
