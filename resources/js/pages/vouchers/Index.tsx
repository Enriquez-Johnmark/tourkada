import { Link, useForm, usePage } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDate, formatPrice, plural } from '@/lib/format';
import type { GiftVoucher, Paginated, SharedProps, VoucherStatus } from '@/types';

interface Props {
    vouchers: Paginated<GiftVoucher>;
    search: string;
    /** What people can still use. */
    left_centavos: number;
    in_use: number;
    is_selling: boolean;
    takes_payments: boolean;
}

export const statusNames: Record<VoucherStatus, string> = {
    unpaid: 'Not paid',
    waiting: 'To check',
    active: 'Active',
    returned: 'Money returned',
};

export default function Index({ vouchers, search, left_centavos, in_use, is_selling, takes_payments }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <PortalLayout
            title="Gift vouchers"
            actions={
                <Button asChild>
                    <Link href="/vouchers/create">Sell a voucher</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                {in_use > 0
                    ? `${formatPrice(left_centavos)} is left on ${plural(in_use, 'voucher')}, for guests to use on a trip.`
                    : 'Someone pays now, and a friend or relative books with the code later.'}
            </p>
            {is_selling && !takes_payments && (
                <p className="max-w-prose rounded-lg border bg-card px-4 py-3">
                    Nobody can buy one on your site yet, because it doesn't say how to pay you.{' '}
                    {auth?.can.manage_company ? (
                        <Link href="/settings/payments" className="font-medium underline underline-offset-4">
                            Say how guests pay
                        </Link>
                    ) : (
                        'Ask an Admin to add that in Settings.'
                    )}
                </p>
            )}
            {!is_selling && (
                <p className="max-w-prose rounded-lg border bg-card px-4 py-3">
                    Your site doesn't sell them now. The ones people have still work.
                </p>
            )}
            <Lookup search={search} />
            {vouchers.data.length === 0 ? (
                <p className="text-muted-foreground">{search ? `No voucher fits “${search}”.` : 'No vouchers yet.'}</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {vouchers.data.map((voucher) => (
                        <li key={voucher.id}>
                            <Link
                                href={`/vouchers/${voucher.id}`}
                                className="flex min-h-14 flex-wrap items-center justify-between gap-x-6 gap-y-1 px-4 py-3 hover:bg-accent focus-visible:-outline-offset-2"
                            >
                                <span className="min-w-0">
                                    <span className="flex flex-wrap items-center gap-2 font-medium">
                                        <span className="break-words">
                                            {voucher.buyer_name ?? voucher.for_name ?? 'No name'}
                                        </span>
                                        <VoucherBadge voucher={voucher} />
                                    </span>
                                    <span className="block text-sm break-words text-muted-foreground">
                                        {voucher.reference}, {formatDate(voucher.created_at)}
                                        {voucher.for_name && voucher.buyer_name && `, for ${voucher.for_name}`}
                                    </span>
                                </span>
                                <span className="text-sm tabular-nums sm:text-right">
                                    <span className="block font-medium">{formatPrice(voucher.amount_centavos)}</span>
                                    {voucher.status === 'active' && (
                                        <span className="block text-muted-foreground">
                                            {formatPrice(voucher.left_centavos)} left
                                        </span>
                                    )}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
            <Pagination page={vouchers} />
        </PortalLayout>
    );
}

export function VoucherBadge({ voucher: { status, left_centavos } }: { voucher: GiftVoucher }) {
    if (status === 'active') {
        return left_centavos === 0 ? <Badge variant="secondary">Used up</Badge> : <Badge>Active</Badge>;
    }

    return <Badge variant="outline">{statusNames[status]}</Badge>;
}

/** Takes a code too. That is why it doesn't put what someone typed in an address: a code pays, and logs keep those. */
function Lookup({ search }: { search: string }) {
    const form = useForm({ search });

    return (
        <form
            role="search"
            className="flex w-full gap-2 sm:max-w-sm"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/vouchers/lookup');
            }}
        >
            <Input
                type="search"
                aria-label="Name, email, number or code"
                placeholder="Name, email, number or code"
                maxLength={255}
                value={form.data.search}
                onChange={(event) => form.setData('search', event.target.value)}
            />
            <Button type="submit" variant="outline" size="icon" aria-label="Search" disabled={form.processing}>
                <Search />
            </Button>
        </form>
    );
}
