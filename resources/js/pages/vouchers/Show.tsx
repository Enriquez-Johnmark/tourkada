import { Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { VoucherToCheck } from '@/components/voucher-to-check';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDate, formatDay, formatPesos } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { VoucherBadge } from '@/pages/vouchers/Index';
import type { GiftVoucher, SharedProps } from '@/types';

interface Use {
    id: number;
    kind: 'payment' | 'refund';
    amount_centavos: number;
    paid_on: string;
    added_by: string | null;
    booking: { id: number; reference: string };
}

interface Props {
    /** Its code is there only while it works. */
    voucher: GiftVoucher & { code: string | null };
    /** The page that the buyer sees. */
    link: string;
    uses: Use[];
    ways: string[];
    today: string;
}

export default function Show({ voucher, link, uses, ways, today }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const [returning, setReturning] = useState(false);
    const isActive = voucher.status === 'active';
    const isUnused = isActive && voucher.left_centavos === voucher.amount_centavos;
    const facts: [string, string | null][] = [
        ['Worth', formatPesos(voucher.amount_centavos)],
        ['Left on it', isActive ? formatPesos(voucher.left_centavos) : null],
        ['Code', voucher.code],
        ['For', voucher.for_name],
        ['Message', voucher.message],
        ['Bought by', [voucher.buyer_name, voucher.buyer_email].filter(Boolean).join(', ') || null],
        ['Paid', paid(voucher)],
        ['Sold by', voucher.added_by],
        ['Checked by', voucher.checked_by],
        ['Refused because', voucher.status === 'unpaid' ? voucher.refusal_reason : null],
        [
            'Money returned',
            voucher.returned_on &&
                `${voucher.returned_way} on ${formatDay(voucher.returned_on)}, by ${voucher.returned_by}`,
        ],
    ];

    return (
        <PortalLayout
            title={`Voucher ${voucher.reference}`}
            back={{ href: '/vouchers', label: 'gift vouchers' }}
            badges={<VoucherBadge voucher={voucher} />}
            actions={
                <>
                    {isActive && (
                        <Button variant="outline" asChild>
                            <a href={link}>Open to print</a>
                        </Button>
                    )}
                    {voucher.buyer_email && isActive && (
                        <ConfirmButton
                            label="Send the email again"
                            title="Send the email again?"
                            description={`The voucher goes to ${voucher.buyer_email} once more.`}
                            href={`/vouchers/${voucher.id}/email`}
                        />
                    )}
                </>
            }
        >
            {!returning && <FieldError message={errors.status} />}
            {voucher.status === 'waiting' && (
                <ul className="rounded-lg border bg-card">
                    <VoucherToCheck voucher={voucher} />
                </ul>
            )}
            {voucher.status === 'unpaid' && (
                <p className="max-w-prose">
                    The buyer hasn't paid yet, so it has no code. An order that nobody pays disappears after a week.
                </p>
            )}
            <dl className="divide-y rounded-lg border bg-card">
                {facts
                    .filter(([, value]) => value)
                    .map(([name, value]) => (
                        <div key={name} className="grid gap-x-6 gap-y-0.5 px-4 py-3 sm:grid-cols-[11rem_1fr]">
                            <dt className="text-muted-foreground">{name}</dt>
                            <dd className="min-w-0 break-words whitespace-pre-line tabular-nums">{value}</dd>
                        </div>
                    ))}
            </dl>
            {voucher.code && (
                <p className="max-w-prose text-sm text-muted-foreground">
                    Whoever has the code can use it, so give it only to the buyer or the person it is for.
                </p>
            )}
            {uses.length > 0 && (
                <section className="grid gap-3">
                    <h2 className="text-lg font-semibold tracking-tight">What it paid for</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {uses.map((use) => (
                            <li key={use.id} className="flex flex-wrap justify-between gap-x-6 gap-y-1 px-4 py-3">
                                <span>
                                    <Link
                                        href={`/bookings/${use.booking.id}`}
                                        className="font-medium tabular-nums underline-offset-4 hover:underline"
                                    >
                                        {use.booking.reference}
                                    </Link>
                                    <span className="block text-sm text-muted-foreground">
                                        {formatDay(use.paid_on)}
                                        {use.added_by ? `, by ${use.added_by}` : ', by the guest'}
                                    </span>
                                </span>
                                <span className="tabular-nums">
                                    {use.kind === 'refund' ? 'Put back: ' : ''}
                                    {formatPesos(use.amount_centavos)}
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {isUnused &&
                (returning ? (
                    <ReturnMoney voucher={voucher} ways={ways} today={today} onClose={() => setReturning(false)} />
                ) : (
                    <Button type="button" variant="outline" className="w-fit" onClick={() => setReturning(true)}>
                        Give the money back
                    </Button>
                ))}
        </PortalLayout>
    );
}

function paid({ status, way, paid_on, payment_number, created_at }: GiftVoucher): string {
    if (status === 'unpaid' || !way || !paid_on) {
        return `Not yet. Ordered on ${formatDate(created_at)}`;
    }

    return `${way} on ${formatDay(paid_on)}${payment_number ? `, number ${payment_number}` : ''}`;
}

interface ReturnProps {
    voucher: GiftVoucher;
    ways: string[];
    today: string;
    onClose: () => void;
}

function ReturnMoney({ voucher, ways, today, onClose }: ReturnProps) {
    const form = useForm({
        way: voucher.way && ways.includes(voucher.way) ? voucher.way : ways[0],
        returned_on: today,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5 rounded-lg border bg-card p-4 sm:p-6"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/vouchers/${voucher.id}/return`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <div className="grid gap-1">
                <h2 className="text-lg font-semibold tracking-tight">Give the money back</h2>
                <p className="max-w-prose text-sm">
                    Send all {formatPesos(voucher.amount_centavos)} yourself first, then write it down here. The code
                    stops working for good.
                </p>
            </div>
            <Pair>
                <Field id="way" label="Sent by" error={errors.way}>
                    <Select value={data.way} onValueChange={(way) => setData('way', way)}>
                        <SelectTrigger id="way" className="w-full" aria-invalid={errors.way ? true : undefined}>
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {ways.map((way) => (
                                <SelectItem key={way} value={way}>
                                    {way}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="returned_on" label="Day" error={errors.returned_on}>
                    <Input
                        id="returned_on"
                        type="date"
                        required
                        max={today}
                        aria-invalid={errors.returned_on ? true : undefined}
                        value={data.returned_on}
                        onChange={(event) => setData('returned_on', event.target.value)}
                    />
                </Field>
            </Pair>
            <FieldError message={errors.status} />
            <div className="flex flex-wrap gap-2">
                <Button type="submit" variant="destructive" disabled={form.processing}>
                    I sent it back
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    Cancel
                </Button>
            </div>
        </form>
    );
}
