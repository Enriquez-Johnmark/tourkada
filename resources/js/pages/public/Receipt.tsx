import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { Buyer } from '@/components/buyer-fields';
import { PrintButton } from '@/components/print-button';
import { SitePage } from '@/components/site-page';
import { tripTimes } from '@/components/tour-dates';
import { formatDay, formatPesos, plural, rateName } from '@/lib/format';
import type { MyTrip } from '@/pages/public/MyBooking';
import type { Money, SharedProps } from '@/types';

interface Line {
    kind: 'guest' | 'extra' | 'discount' | 'cancellation_fee' | 'no_show';
    name: string | null;
    count: number;
    amount_centavos: number;
}

interface Paid {
    id: number;
    is_refund: boolean;
    paid_on: string;
    way: string;
    reference: string | null;
    amount_centavos: number;
}

interface Props {
    seller: {
        name: string;
        tax_number: string;
        address: string;
        is_vat_registered: boolean;
    };
    reference: string;
    guest: string | null;
    buyer: Buyer | null;
    trip: MyTrip;
    lines: Line[];
    payments: Paid[];
    /** The numbers of the invoices that the company wrote for this booking. */
    invoices: string[];
    money: Money;
    today: string;
}

/** What was booked and paid, on one sheet of paper. It is never an invoice, and says so (BR-21a). */
export default function Receipt({
    seller,
    reference,
    guest,
    buyer,
    trip,
    lines,
    payments,
    invoices,
    money,
    today,
}: Props) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SitePage title="Payment receipt" intro={`Booking ${reference}, as of ${formatDay(today)}`}>
            <div className="mx-auto grid w-full max-w-7xl gap-8 px-5 pt-8 sm:px-8 print:pt-6">
                <div className="flex flex-wrap items-center gap-x-6 gap-y-3 print:hidden">
                    <PrintButton label="Print or save as PDF" isMain />
                    <p className="max-w-[48ch] text-muted-foreground">
                        It always shows the booking as it is now. Print it again after another payment.
                    </p>
                </div>
                <article className="grid max-w-3xl gap-8 rounded-3xl border border-(--brand-line) p-6 text-base sm:p-10 print:max-w-none print:gap-6 print:rounded-none print:border-0 print:p-0">
                    <div className="grid gap-8 sm:grid-cols-2 print:grid-cols-2">
                        <Party title="Paid to">
                            <p className="font-bold">{seller.name}</p>
                            {seller.name !== site.name && <p>{site.name}</p>}
                            <p>{seller.address}</p>
                            <p className="tabular-nums">
                                {seller.is_vat_registered ? 'VAT Reg TIN' : 'Non-VAT Reg TIN'} {seller.tax_number}
                            </p>
                        </Party>
                        <Party title="Paid by">
                            <p className="font-bold">{buyer?.name ?? guest ?? 'The guest'}</p>
                            {buyer && <p>{buyer.address}</p>}
                            {buyer?.tax_number && <p className="tabular-nums">TIN {buyer.tax_number}</p>}
                            {buyer && guest && <p>For the booking of {guest}</p>}
                        </Party>
                    </div>
                    <div className="grid gap-1">
                        <h2 className="text-xl font-bold tracking-tight">{trip.title}</h2>
                        <p>{tripTimes(trip, trip.is_ride ? 'pick-up at' : undefined)}</p>
                    </div>
                    <Sums
                        title="What was booked"
                        rows={lines.map((line) => ({
                            key: `${line.kind}${line.name}`,
                            name: lineName(line, trip.is_ride),
                            amount: line.amount_centavos,
                        }))}
                        total={['Total', money.owed_centavos]}
                    />
                    <Sums
                        title="What was paid"
                        rows={payments.map((payment) => ({
                            key: payment.id,
                            name: `${payment.is_refund ? 'Given back' : 'Paid'} on ${formatDay(payment.paid_on)}, ${payment.way}`,
                            detail: payment.reference && `Reference ${payment.reference}`,
                            amount: payment.is_refund ? -payment.amount_centavos : payment.amount_centavos,
                        }))}
                        total={['Paid in all', money.paid_centavos]}
                    />
                    <p className="text-lg font-bold tabular-nums">{left(money.left_centavos)}</p>
                    <div className="grid gap-2 border-t border-(--brand-line) pt-6">
                        <p className="font-bold">THIS DOCUMENT IS NOT VALID FOR CLAIM OF INPUT TAX.</p>
                        <p className="max-w-prose">
                            {invoices.length > 0
                                ? `The invoice for this booking is number ${invoices.join(' and ')}.`
                                : `This is not an invoice. ${seller.name} gives the invoice for this booking.`}
                        </p>
                    </div>
                </article>
            </div>
        </SitePage>
    );
}

function Party({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="grid min-w-0 content-start gap-0.5 break-words whitespace-pre-line">
            <h2 className="text-muted-foreground">{title}</h2>
            {children}
        </section>
    );
}

interface SumsProps {
    title: string;
    rows: { key: string | number; name: string; detail?: string | null; amount: number }[];
    total: [name: string, amount: number];
}

function Sums({ title, rows, total }: SumsProps) {
    return (
        <table className="w-full tabular-nums">
            <caption className="pb-2 text-left font-bold">{title}</caption>
            <thead className="sr-only">
                <tr>
                    <th scope="col">For</th>
                    <th scope="col">Amount</th>
                </tr>
            </thead>
            <tbody className="border-y border-(--brand-line)">
                {rows.map(({ key, name, detail, amount }) => (
                    <tr key={key} className="align-baseline">
                        <td className="py-2 pr-6 break-words">
                            {name}
                            {detail && <span className="block break-words text-muted-foreground">{detail}</span>}
                        </td>
                        <td className="py-2 text-right whitespace-nowrap">{formatPesos(amount)}</td>
                    </tr>
                ))}
            </tbody>
            <tfoot>
                <tr className="font-bold">
                    <th scope="row" className="pt-2 pr-6 text-left">
                        {total[0]}
                    </th>
                    <td className="pt-2 text-right whitespace-nowrap">{formatPesos(total[1])}</td>
                </tr>
            </tfoot>
        </table>
    );
}

function lineName({ kind, name, count }: Line, isRide: boolean): string {
    switch (kind) {
        case 'guest':
            // A van has one price, whoever is in it...
            return isRide ? 'The van with its driver' : `${plural(count, 'guest')}, ${rateName(name)}`;
        case 'extra':
            return count > 1 ? `${name} × ${count}` : (name ?? 'Extra');
        case 'discount':
            return 'Discount';
        case 'cancellation_fee':
            return count > 1 ? `Cancellation fee for ${count} guests` : 'Cancellation fee';
        case 'no_show':
            return count > 1 ? `${count} guests who didn’t come` : 'A guest who didn’t come';
    }
}

function left(centavos: number): string {
    if (centavos === 0) {
        return 'Everything is paid.';
    }

    return centavos > 0
        ? `${formatPesos(centavos)} is left to pay.`
        : `${formatPesos(-centavos)} goes back to the guest.`;
}
