import { Link, usePage } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { PaymentRow } from '@/components/payments';
import { Button } from '@/components/ui/button';
import { VoucherToCheck } from '@/components/voucher-to-check';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay } from '@/lib/format';
import type { GiftVoucher, Payment, SharedProps } from '@/types';

interface Row extends Payment {
    booking: { id: number; reference: string; lead_guest: string | null; package: string; departs_on: string };
}

interface Props {
    waiting: Row[];
    recent: Row[];
    has_ways: boolean;
    /** Whether guests pay or paid online. */
    takes_online: boolean;
    /** What to look at among the online payments. */
    to_match: number;
    /** Gift vouchers whose buyer sent a receipt. */
    vouchers: GiftVoucher[];
}

export default function Index({ waiting, recent, has_ways, takes_online, to_match, vouchers }: Props) {
    const { auth, errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;

    return (
        <PortalLayout
            title="Payments"
            actions={
                takes_online && (
                    <Button variant="outline" asChild>
                        <Link href="/payments/online">
                            Online payments{to_match > 0 && ` (${to_match} to look at)`}
                        </Link>
                    </Button>
                )
            }
        >
            <FieldError message={errors.status} />
            {!has_ways && (
                <p className="max-w-prose rounded-lg border bg-card px-4 py-3">
                    Guests can't see how to pay you yet.{' '}
                    {auth?.can.manage_company ? (
                        <Link href="/settings/payments" className="font-medium underline underline-offset-4">
                            Add your GCash or bank account
                        </Link>
                    ) : (
                        'Ask an Admin to add your GCash or bank account in Settings.'
                    )}
                </p>
            )}
            <section className="grid gap-3">
                <h2 className="font-semibold">To check</h2>
                {vouchers.length > 0 && (
                    <ul className="divide-y rounded-lg border bg-card">
                        {vouchers.map((voucher) => (
                            <VoucherToCheck key={voucher.id} voucher={voucher} />
                        ))}
                    </ul>
                )}
                {waiting.length > 0 && <Rows rows={waiting} />}
                {waiting.length + vouchers.length === 0 && (
                    <p className="text-muted-foreground">
                        Nothing to check. When a guest shows you a receipt, it appears here.
                    </p>
                )}
            </section>
            {recent.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="font-semibold">Latest</h2>
                    <Rows rows={recent} />
                </section>
            )}
        </PortalLayout>
    );
}

function Rows({ rows }: { rows: Row[] }) {
    return (
        <ul className="divide-y rounded-lg border bg-card">
            {rows.map((payment) => (
                <PaymentRow key={payment.id} payment={payment}>
                    <p className="break-words">
                        <Link
                            href={`/bookings/${payment.booking.id}`}
                            className="font-medium underline underline-offset-4"
                        >
                            {payment.booking.lead_guest ?? payment.booking.reference}
                        </Link>
                        , {payment.booking.package}, {formatDay(payment.booking.departs_on)}
                    </p>
                </PaymentRow>
            ))}
        </ul>
    );
}
