import { usePage } from '@inertiajs/react';
import type { TourDate } from '@/components/booking-card';
import { formatDays, formatPrice, formatTime, rateName } from '@/lib/format';
import type { Extra, SharedProps } from '@/types';

/** How many dates fit on paper without taking a page of their own. */
const DATES_ON_PAPER = 12;

/** What the calendar and the booking card say, for paper. */
export function PrintedDates({ dates, extras }: { dates: TourDate[]; extras: Extra[] }) {
    const open = dates.filter(({ availability }) => availability === 'open').slice(0, DATES_ON_PAPER);

    if (open.length === 0) {
        return null;
    }

    return (
        <section className="hidden gap-3 print:grid print:break-inside-avoid">
            <h2 className="text-2xl font-bold tracking-tight">Dates and prices for each guest</h2>
            <table className="w-full border-collapse">
                <tbody>
                    {open.map((date) => (
                        <tr key={date.id} className="border-t align-top">
                            <th scope="row" className="py-1.5 pr-6 text-left font-semibold">
                                {formatDays(date.departs_on, date.last_day)},{' '}
                                {formatTime(date.departure_time, date.time_zone)}
                            </th>
                            <td className="py-1.5 text-right">
                                {date.rates
                                    .map((rate) =>
                                        date.rates.length > 1
                                            ? `${rateName(rate.name)} ${formatPrice(rate.price_centavos)}`
                                            : formatPrice(rate.price_centavos),
                                    )
                                    .join(', ')}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            {extras.length > 0 && (
                <p>
                    You can add:{' '}
                    {extras
                        .map(
                            ({ name, price_centavos, per }) =>
                                `${name} (${formatPrice(price_centavos)}${per === 'booking' ? ' for your whole group' : ''})`,
                        )
                        .join(', ')}
                    .
                </p>
            )}
            <p>Dates and prices can change, and seats can run out. Our website has the latest.</p>
        </section>
    );
}

/** The way back to the company from a sheet of paper. */
export function PrintedContact({ url }: { url: string }) {
    const { name, contact } = usePage<SharedProps>().props.site;

    return (
        <section className="hidden gap-1 border-t pt-4 print:grid print:break-inside-avoid">
            <h2 className="text-xl font-bold tracking-tight">Book or ask {name}</h2>
            <p className="break-all">{url}</p>
            <p>{[contact?.phone, contact?.email].filter(Boolean).join(', ')}</p>
        </section>
    );
}
