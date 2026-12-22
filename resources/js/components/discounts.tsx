import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { formatDateTime, formatDiscount, formatPesos } from '@/lib/format';
import type { Discount, DiscountRequest } from '@/types';

interface Props {
    /** What each discount is for, and what it takes off. */
    given: { from: string; discount: Discount | null }[];
    requests: DiscountRequest[];
    /** The buttons under a request that waits for an answer. */
    actions?: (request: DiscountRequest) => ReactNode;
}

const statusNames = { pending: 'Waiting', approved: 'Approved', refused: 'Refused' };

/** The discounts of a booking, and what its agent asked for. */
export function Discounts({ given, requests, actions }: Props) {
    const applied = given.filter((item) => item.discount !== null).length;

    return (
        <>
            {given.length > 0 && (
                <ul className="grid gap-1 text-sm">
                    {given.map(({ from, discount }) => (
                        <li key={from}>
                            {from}: {discount ? `${formatDiscount(discount)} each guest's price` : 'no discount'}
                        </li>
                    ))}
                </ul>
            )}
            {applied > 1 && <p className="text-sm text-muted-foreground">Only the larger one applies.</p>}
            {requests.length > 0 && (
                <ul className="divide-y rounded-lg border bg-card">
                    {requests.map((request) => (
                        <li
                            key={request.id}
                            className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                        >
                            <div className="grid min-w-0 gap-1">
                                <p className="flex flex-wrap items-center gap-2">
                                    <span className="font-medium">
                                        {request.agent} asked for {formatDiscount(request.discount)}
                                    </span>
                                    <Badge variant={request.status === 'pending' ? 'outline' : 'secondary'}>
                                        {statusNames[request.status]}
                                    </Badge>
                                </p>
                                <p className="break-words text-muted-foreground">
                                    {formatDateTime(request.created_at)}. Reason: {request.reason}
                                </p>
                                {request.refusal_reason && (
                                    <p className="break-words">Refused because: {request.refusal_reason}</p>
                                )}
                            </div>
                            {request.status === 'pending' && actions?.(request)}
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

/** A guest's price, after the discount. */
export function GuestPrice({ price, discount }: { price: number; discount: number }) {
    return (
        <>
            {formatPesos(price - discount)}
            {discount > 0 && ` (${formatPesos(discount)} off)`}
        </>
    );
}
