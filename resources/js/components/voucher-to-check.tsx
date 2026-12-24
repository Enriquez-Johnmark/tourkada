import { Link } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { ReasonButton } from '@/components/reason-button';
import { formatDay, formatPesos } from '@/lib/format';
import type { GiftVoucher } from '@/types';

/** The receipt for a gift voucher, with the two answers. */
export function VoucherToCheck({ voucher }: { voucher: GiftVoucher }) {
    const amount = formatPesos(voucher.amount_centavos);
    const page = `/vouchers/${voucher.id}`;

    return (
        <li className="flex flex-wrap items-start gap-x-4 gap-y-3 px-4 py-3 text-sm">
            {voucher.has_proof && (
                <a
                    href={`${page}/proof`}
                    target="_blank"
                    rel="noreferrer"
                    className="shrink-0 rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                >
                    <img
                        src={`${page}/proof`}
                        alt={`Receipt for ${amount}. Open it large.`}
                        loading="lazy"
                        className="h-40 w-28 rounded-md border object-cover object-top"
                    />
                </a>
            )}
            <div className="grid min-w-0 flex-1 basis-56 gap-1">
                <strong className="text-base font-semibold tabular-nums">{amount}</strong>
                <p className="break-words">
                    {voucher.way}
                    {voucher.paid_on && ` on ${formatDay(voucher.paid_on)}`}
                    {voucher.payment_number && (
                        <>
                            . Number <span className="font-medium tabular-nums">{voucher.payment_number}</span>
                        </>
                    )}
                </p>
                <p className="break-words">
                    <Link href={page} className="font-medium underline underline-offset-4">
                        Gift voucher {voucher.reference}
                    </Link>
                    {voucher.buyer_name && `, bought by ${voucher.buyer_name}`}
                </p>
            </div>
            <div className="flex gap-2">
                <ConfirmButton
                    label="Accept"
                    variant="default"
                    title={`Is ${amount} in your ${voucher.way} account?`}
                    description="Look in the account itself, because a receipt can be faked. Accepting sends the voucher with its code, and can't be undone."
                    href={`${page}/acceptance`}
                />
                <ReasonButton
                    label="Refuse"
                    name={amount}
                    title="Refuse this payment?"
                    description="The buyer gets an email with your reason, and can send it again."
                    hint="For example: No payment with this number arrived."
                    keep="Go back"
                    href={`${page}/refusal`}
                />
            </div>
        </li>
    );
}
