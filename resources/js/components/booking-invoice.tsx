import { router, useForm } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import { type Buyer, BuyerFields, typedBuyer } from '@/components/buyer-fields';
import { ChangeButtons } from '@/components/change-list';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatDate, formatDay, formatPesos } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Invoice } from '@/types';

export interface BookingInvoice {
    buyer: Buyer | null;
    /** When the guest or the office said whose name goes on it. */
    asked_at: string | null;
    lines: Invoice[];
    no_invoice_reason: string | null;
    /** What an invoice for the whole booking is for. */
    owed_centavos: number;
    today: string;
}

interface Props {
    bookingId: number;
    invoice: BookingInvoice;
    /** Who books, for an invoice without another name. */
    leadGuest: string | null;
}

/** The number of the invoice that the company made elsewhere, and whose name goes on it. */
export function BookingInvoices({ bookingId, invoice, leadGuest }: Props) {
    const { buyer, asked_at, lines, no_invoice_reason } = invoice;
    const [open, setOpen] = useState<'buyer' | 'number' | null>(null);
    const path = `/bookings/${bookingId}`;
    const close = () => setOpen(null);

    return (
        <section aria-labelledby="invoice" className="grid gap-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="grid gap-0.5">
                    <h2 id="invoice" className="text-lg font-semibold tracking-tight">
                        Invoice
                    </h2>
                    <p className="max-w-prose break-words">{standing()}</p>
                </div>
                {open === null && (
                    <div className="flex flex-wrap gap-2">
                        <Button type="button" variant="outline" onClick={() => setOpen('number')}>
                            Add its number
                        </Button>
                        {lines.length === 0 &&
                            (no_invoice_reason === null ? (
                                <ReasonButton
                                    label="None needed"
                                    title="Take this booking off the list?"
                                    description="It leaves the bookings that still need an invoice. You can put it back."
                                    hint="Such as “It is on the invoice of the agency”."
                                    keep="Keep it on the list"
                                    href={`${path}/invoice-exemption`}
                                    isSafe
                                />
                            ) : (
                                <Button
                                    type="button"
                                    variant="outline"
                                    onClick={() => router.delete(`${path}/invoice-exemption`, { preserveScroll: true })}
                                >
                                    It needs one after all
                                </Button>
                            ))}
                    </div>
                )}
            </div>
            {open === 'number' && <AddInvoice path={path} invoice={invoice} onClose={close} />}
            {lines.length > 0 && (
                <ul className="divide-y rounded-lg border bg-card">
                    {lines.map((line) => (
                        <li
                            key={line.id}
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 px-4 py-3"
                        >
                            <div className="min-w-0">
                                <p className="font-medium break-words">
                                    {line.number}, {formatPesos(line.amount_centavos)}
                                </p>
                                <p className="text-sm text-muted-foreground">
                                    {formatDay(line.issued_on)}, added by {line.added_by}
                                </p>
                            </div>
                            <ConfirmButton
                                label="Take off"
                                title={`Take invoice ${line.number} off this booking?`}
                                description="Do this when the number is wrong. The audit log keeps it."
                                href={`/invoices/${line.id}`}
                                method="delete"
                            />
                        </li>
                    ))}
                </ul>
            )}
            {open === 'buyer' ? (
                <BuyerForm path={path} buyer={buyer} onClose={close} />
            ) : (
                <div className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3 rounded-lg border bg-card px-4 py-3">
                    <dl className="grid min-w-0 gap-1 text-sm">
                        <dt className="text-muted-foreground">Write it to</dt>
                        {buyer ? (
                            <dd className="grid gap-0.5 break-words whitespace-pre-line">
                                <span className="text-base font-medium">{buyer.name}</span>
                                <span>{buyer.address}</span>
                                <span>{buyer.tax_number ? `TIN ${buyer.tax_number}` : 'No TIN given'}</span>
                                {asked_at && (
                                    <span className="text-muted-foreground">Given on {formatDate(asked_at)}</span>
                                )}
                            </dd>
                        ) : (
                            <dd>
                                <span className="text-base font-medium">{leadGuest ?? 'The lead guest'}</span>
                                <span className="block text-muted-foreground">Nobody gave another name.</span>
                            </dd>
                        )}
                    </dl>
                    {open === null && (
                        <div className="flex flex-wrap gap-2">
                            <Button type="button" variant="outline" onClick={() => setOpen('buyer')}>
                                {buyer ? 'Change the name' : 'Use another name'}
                            </Button>
                            {buyer && (
                                <ConfirmButton
                                    label="Remove the name"
                                    title="Write it to the lead guest again?"
                                    description={`${buyer.name}, with the address and tax number, is removed from this booking.`}
                                    href={`${path}/invoice-details`}
                                    method="delete"
                                />
                            )}
                        </div>
                    )}
                </div>
            )}
        </section>
    );

    function standing(): ReactNode {
        if (lines.length > 0) {
            const written = lines.reduce((sum, line) => sum + line.amount_centavos, 0);

            return written === invoice.owed_centavos
                ? 'Written.'
                : `Written for ${formatPesos(written)}, but the booking is ${formatPesos(invoice.owed_centavos)} now. Correct that in your own books.`;
        }

        if (no_invoice_reason !== null) {
            return `None needed: ${no_invoice_reason}`;
        }

        return 'Not written yet. Write it as you always do, then add its number here.';
    }
}

function AddInvoice({ path, invoice, onClose }: { path: string; invoice: BookingInvoice; onClose: () => void }) {
    const written = invoice.lines.reduce((sum, line) => sum + line.amount_centavos, 0);
    const left = invoice.owed_centavos - written;
    const form = useForm<{ number: string; issued_on: string; amount_centavos: number | null }>({
        number: '',
        issued_on: invoice.today,
        amount_centavos: left > 0 ? left : null,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5 rounded-lg border bg-card p-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`${path}/invoices`, { preserveScroll: true, onError: focusFirstError, onSuccess: onClose });
            }}
        >
            <Field
                id="number"
                label="Number on the invoice"
                hint="As it is printed. Each number belongs to one booking."
                error={errors.number}
            >
                <Input
                    id="number"
                    className="max-w-72"
                    autoFocus
                    required
                    maxLength={40}
                    autoComplete="off"
                    aria-invalid={errors.number ? true : undefined}
                    value={data.number}
                    onChange={(event) => setData('number', event.target.value)}
                />
            </Field>
            <Pair>
                <Field id="amount_centavos" label="Amount" error={errors.amount_centavos}>
                    <MoneyInput
                        id="amount_centavos"
                        required
                        aria-invalid={errors.amount_centavos ? true : undefined}
                        centavos={data.amount_centavos}
                        onCentavosChange={(amount) => setData('amount_centavos', amount)}
                    />
                </Field>
                <Field id="issued_on" label="Day on the invoice" error={errors.issued_on}>
                    <Input
                        id="issued_on"
                        type="date"
                        required
                        max={invoice.today}
                        aria-invalid={errors.issued_on ? true : undefined}
                        value={data.issued_on}
                        onChange={(event) => setData('issued_on', event.target.value)}
                    />
                </Field>
            </Pair>
            <FieldError message={errors.status} />
            <ChangeButtons label="Save invoice number" processing={form.processing} onCancel={onClose} />
        </form>
    );
}

function BuyerForm({ path, buyer, onClose }: { path: string; buyer: Buyer | null; onClose: () => void }) {
    const form = useForm({ buyer: typedBuyer(buyer) });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5 rounded-lg border bg-card p-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`${path}/invoice-details`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: onClose,
                });
            }}
        >
            <BuyerFields
                buyer={form.data.buyer}
                onChange={(changes) => form.setData('buyer', { ...form.data.buyer, ...changes })}
                errors={errors}
            />
            <FieldError message={errors.status} />
            <ChangeButtons label="Save name" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
