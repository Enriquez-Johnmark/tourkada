import { FeeList } from '@/components/fee-table';
import { formatPesos } from '@/lib/format';
import type { Terms as TermsShape } from '@/types';

/** What a customer accepts before booking, in the company's own words. */
export function Terms({ terms }: { terms: TermsShape }) {
    return (
        <div className="grid gap-6">
            <div className="grid gap-2">
                <h3 className="text-lg font-bold">If you cancel</h3>
                <FeeList steps={terms.cancellation_fees} className="text-base text-foreground" />
                {terms.non_refundable_centavos > 0 && (
                    <p>At least {formatPesos(terms.non_refundable_centavos)} for each guest is never refunded.</p>
                )}
                <p className="text-muted-foreground">Cancelling before we confirm your booking costs nothing.</p>
                {terms.cancellation_policy && (
                    <p className="max-w-[70ch] whitespace-pre-line">{terms.cancellation_policy}</p>
                )}
            </div>
            {terms.booking_terms && (
                <div className="grid gap-2">
                    <h3 className="text-lg font-bold">Booking terms</h3>
                    <p className="max-w-[70ch] whitespace-pre-line">{terms.booking_terms}</p>
                </div>
            )}
            {terms.waiver && (
                <div className="grid gap-2">
                    <h3 className="text-lg font-bold">Waiver</h3>
                    <p>Every guest signs this on their phone before the trip:</p>
                    <p className="max-w-[70ch] whitespace-pre-line">{terms.waiver}</p>
                </div>
            )}
        </div>
    );
}
