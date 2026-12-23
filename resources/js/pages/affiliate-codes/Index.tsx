import { Link } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDiscount, plural } from '@/lib/format';
import type { AffiliateCode, Paginated } from '@/types';

type Code = AffiliateCode & { bookings_count: number };

interface Props {
    codes: Paginated<Code>;
    /** How many bookings have the discount of each code with a limit. */
    discounted: Record<number, number>;
    today: string;
}

export default function Index({ codes, discounted, today }: Props) {
    return (
        <PortalLayout
            title="Codes"
            actions={
                <Button asChild>
                    <Link href="/affiliate-codes/create">New code</Link>
                </Button>
            }
        >
            {codes.data.length === 0 ? (
                <p className="max-w-prose text-muted-foreground">
                    No codes yet. An agent's code shows who sent a customer, and it can give the customer a discount. A
                    promo code of your own only gives a discount.
                </p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Code</TableHead>
                                <TableHead>Discount</TableHead>
                                <TableHead className="text-right">Bookings</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {codes.data.map((code) => (
                                <TableRow key={code.id}>
                                    <TableCell className="whitespace-normal">
                                        <Link
                                            href={`/affiliate-codes/${code.id}/edit`}
                                            className="font-medium underline-offset-4 hover:underline"
                                        >
                                            {code.code}
                                        </Link>{' '}
                                        {!code.is_active && <Badge variant="secondary">Off</Badge>}
                                        <p className="text-muted-foreground">{code.agent?.name ?? 'Promo code'}</p>
                                    </TableCell>
                                    <TableCell className="whitespace-normal">
                                        {code.discount ? formatDiscount(code.discount) : 'None'}
                                        {code.discount && <p className="text-muted-foreground">{days(code, today)}</p>}
                                        {code.max_bookings && (
                                            <p className="text-muted-foreground tabular-nums">
                                                {discounted[code.id] ?? 0} of {plural(code.max_bookings, 'booking')}
                                            </p>
                                        )}
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">{code.bookings_count}</TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={codes} />
        </PortalLayout>
    );
}

/** When the discount applies, in words. */
function days({ starts_on, ends_on }: AffiliateCode, today: string): string | null {
    if (ends_on && ends_on < today) {
        return `Ended ${formatDay(ends_on)}`;
    }

    if (starts_on && starts_on > today) {
        return `Starts ${formatDay(starts_on)}`;
    }

    return ends_on && `Until ${formatDay(ends_on)}`;
}
