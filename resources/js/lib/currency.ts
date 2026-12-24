import { useEffect, useSyncExternalStore } from 'react';

/** The European Central Bank's rates of one day. They are only a guide. */
interface Rates {
    day: string;
    /** How much of each currency is one peso. */
    per_peso: Record<string, number>;
}

interface Choice {
    /** Such as USD, or nothing for pesos alone. */
    currency: string;
    /** Undefined until they are here, and null when there are none. */
    rates: Rates | null | undefined;
}

/** In the order of their names, as the list shows them. */
export const CURRENCIES = [
    ['AUD', 'Australian dollars'],
    ['GBP', 'British pounds'],
    ['CAD', 'Canadian dollars'],
    ['CNY', 'Chinese yuan'],
    ['DKK', 'Danish kroner'],
    ['EUR', 'Euros'],
    ['HKD', 'Hong Kong dollars'],
    ['INR', 'Indian rupees'],
    ['JPY', 'Japanese yen'],
    ['KRW', 'Korean won'],
    ['MYR', 'Malaysian ringgit'],
    ['NZD', 'New Zealand dollars'],
    ['NOK', 'Norwegian kroner'],
    ['SGD', 'Singapore dollars'],
    ['SEK', 'Swedish kronor'],
    ['CHF', 'Swiss francs'],
    ['USD', 'US dollars'],
] as const;

const KEY = 'tourkada.currency';
const PESOS: Choice = { currency: '', rates: undefined };
let choice: Choice | null = null;
let isAsking = false;
const listeners = new Set<() => void>();

function read(): Choice {
    if (choice === null) {
        let kept = '';

        try {
            kept = localStorage.getItem(KEY) ?? '';
        } catch {
            // A private window may refuse, and then the choice lasts for one page...
        }

        choice = { ...PESOS, currency: CURRENCIES.some(([code]) => code === kept) ? kept : '' };
    }

    return choice;
}

function change(changes: Partial<Choice>) {
    choice = { ...read(), ...changes };
    listeners.forEach((listener) => listener());
}

async function ask() {
    if (isAsking) {
        return;
    }

    isAsking = true;

    try {
        const response = await fetch('/exchange-rates', { headers: { Accept: 'application/json' } });
        change({ rates: response.ok ? ((await response.json()) as Rates | null) : null });
    } catch {
        change({ rates: null });
    } finally {
        isAsking = false;
    }
}

export function chooseCurrency(currency: string) {
    try {
        localStorage.setItem(KEY, currency);
    } catch {
        // See above...
    }

    // Someone who tries again after a failure deserves a new try...
    change({ currency, rates: read().rates ?? undefined });
}

function subscribe(listener: () => void) {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

/** The currency a guest wants to see next to pesos. The rates come only once somebody wants one. */
export function useCurrency(): Choice {
    const current = useSyncExternalStore(subscribe, read, () => PESOS);
    const isMissing = current.currency !== '' && current.rates === undefined;

    useEffect(() => {
        if (isMissing) {
            void ask();
        }
    }, [isMissing]);

    return current;
}

/** Such as "about USD 155", because many countries write $. Small amounts keep two decimals. */
export function guidePrice(centavos: number, { currency, rates }: Choice): string | null {
    const rate = rates?.per_peso[currency];

    if (!rate) {
        return null;
    }

    const amount = (centavos / 100) * rate;
    const digits = amount !== 0 && Math.abs(amount) < 10 ? 2 : 0;

    return `about ${new Intl.NumberFormat('en-PH', {
        style: 'currency',
        currency,
        currencyDisplay: 'code',
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(amount)}`;
}
