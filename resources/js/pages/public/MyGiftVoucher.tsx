import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { useState } from 'react';
import { type Online, PayOnline, SendMoney } from '@/components/pay-forms';
import { PrintButton } from '@/components/print-button';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { VoucherCard } from '@/components/voucher-card';
import { formatPesos, formatPrice } from '@/lib/format';
import type { PaymentWay, SharedProps, VoucherStatus } from '@/types';

interface Props {
    /** The signed address of this page, which also takes the receipt. */
    action: string;
    /** Where the company's site is, for the printed voucher. */
    site_url: string;
    status: VoucherStatus;
    reference: string;
    amount_centavos: number;
    left_centavos: number;
    for_name: string | null;
    message: string | null;
    buyer_name: string | null;
    /** Only once the voucher works. */
    code: string | null;
    refusal_reason: string | null;
    online: Online | null;
    ways: PaymentWay[];
    today: string;
}

/** First how to pay for a voucher, and then the voucher itself. */
export default function MyGiftVoucher(props: Props) {
    const { site } = usePage<SharedProps>().props;
    const { status, reference, amount_centavos, left_centavos, for_name, message, buyer_name, code, site_url } = props;
    const isUsed = status === 'active' && left_centavos === 0;

    return (
        <SitePage title={title()} intro={intro()}>
            <div className="mx-auto grid max-w-7xl gap-12 px-5 pt-10 text-lg sm:px-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,28rem)] lg:gap-16 print:block print:pt-6">
                <div className="grid min-w-0 content-start gap-8 print:hidden">
                    {status === 'unpaid' && <Pay {...props} />}
                    {code && !isUsed && (
                        <>
                            <ol className="grid max-w-prose list-decimal gap-3 pl-6">
                                <li>Print it, or send the code to whoever gets it.</li>
                                <li>They book any trip on this site.</li>
                                <li>They type the code on the page where they pay.</li>
                            </ol>
                            <p className="max-w-prose text-base text-muted-foreground">
                                Whoever has the code can use it, so keep it safe like cash. What a trip doesn’t use
                                stays on the voucher.
                            </p>
                            <div className="flex flex-wrap gap-3">
                                <PrintButton label="Print the voucher" isMain />
                                <Button asChild variant="outline" className="h-11 px-5 text-base">
                                    <Link href="/">See the trips</Link>
                                </Button>
                            </div>
                        </>
                    )}
                </div>
                <div className={cn('grid content-start gap-3', status !== 'unpaid' && 'max-lg:order-first')}>
                    <VoucherCard
                        company={site.name}
                        amount={amount_centavos}
                        forName={for_name}
                        message={message}
                        from={buyer_name}
                        seed={reference}
                    >
                        {code && (
                            <div className="grid gap-1">
                                <p className="text-base text-muted-foreground">Code</p>
                                <p className="text-2xl font-bold tracking-wide tabular-nums sm:text-3xl">{code}</p>
                                {left_centavos < amount_centavos && (
                                    <p className="pt-2 font-medium">{formatPesos(left_centavos)} is left on it.</p>
                                )}
                                <p className="pt-2 text-base break-words">
                                    Book at {site_url.replace(/^https?:\/\//, '')} and type this code when you pay. It
                                    never expires.
                                </p>
                            </div>
                        )}
                    </VoucherCard>
                    <p className="text-base text-muted-foreground">Voucher {reference}</p>
                </div>
            </div>
        </SitePage>
    );

    function title(): string {
        if (isUsed) {
            return 'Everything on it is used';
        }

        return {
            unpaid: `Pay ${formatPrice(amount_centavos)}`,
            waiting: 'We’re checking your payment',
            active: 'Your gift voucher',
            returned: 'This voucher is returned',
        }[status];
    }

    function intro(): string {
        if (isUsed) {
            return 'We hope it was a good trip!';
        }

        return {
            unpaid: 'As soon as we have the money, you get the voucher with its code by email.',
            waiting: 'You don’t have to do anything. We email you the voucher as soon as we see the money.',
            active: 'It works now. The code is on the voucher.',
            returned: 'We sent the money back, so its code doesn’t work any more.',
        }[status];
    }
}

function Pay({ action, reference, amount_centavos, refusal_reason, online, ways, today }: Props) {
    const [transfers, setTransfers] = useState(false);

    return (
        <>
            {refusal_reason && (
                <p className="max-w-prose rounded-2xl border border-destructive px-5 py-4 text-base">
                    We couldn’t find your payment. {refusal_reason} You can send the receipt again below.
                </p>
            )}
            {online && <PayOnline online={online} amount={amount_centavos} left={amount_centavos} />}
            {online && ways.length > 0 && !transfers && (
                <Button variant="outline" className="h-12 w-fit px-5 text-base" onClick={() => setTransfers(true)}>
                    Send the money yourself instead
                </Button>
            )}
            {ways.length > 0 && (!online || transfers) && (
                <SendMoney action={action} reference={reference} ways={ways} today={today} amount={amount_centavos} />
            )}
            {!online && ways.length === 0 && <p>Contact us, and we tell you how to pay.</p>}
        </>
    );
}
