import { usePage } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Terms } from '@/components/terms';
import { Input } from '@/components/ui/input';
import { formatDiscount } from '@/lib/format';
import type { Discount, SharedProps, Terms as TermsShape } from '@/types';

/** What the server said about a promo code. */
export interface CheckedCode {
    text: string;
    is_known: boolean;
    discount: Discount | null;
}

interface AcceptTermsProps {
    terms: TermsShape;
    accepts: boolean;
    onAccept: (accepts: boolean) => void;
    /** Nothing when the company sends no news. */
    news: boolean | null;
    onNews: (wants: boolean) => void;
    error?: string;
}

export function AcceptTerms({ terms, accepts, onAccept, news, onNews, error }: AcceptTermsProps) {
    return (
        <section aria-labelledby="terms" className="grid gap-5">
            <h2 id="terms" className="text-2xl font-bold tracking-tight">
                Terms
            </h2>
            <Terms terms={terms} />
            <div className="grid gap-2">
                <label className="flex min-h-11 items-start gap-3 py-2 font-medium">
                    <input
                        type="checkbox"
                        required
                        className="mt-0.5 size-5 shrink-0 accent-primary"
                        checked={accepts}
                        aria-invalid={error ? true : undefined}
                        onChange={(event) => onAccept(event.target.checked)}
                    />
                    I accept these terms and the fees for cancelling.
                </label>
                <FieldError message={error} />
                {news !== null && (
                    <label className="flex min-h-11 items-start gap-3 py-2">
                        <input
                            type="checkbox"
                            className="mt-0.5 size-5 shrink-0 accent-primary"
                            checked={news}
                            onChange={(event) => onNews(event.target.checked)}
                        />
                        <span>
                            Email me new trips and offers too.
                            <span className="block text-muted-foreground">
                                You don't have to. We ask you once more by email first.
                            </span>
                        </span>
                    </label>
                )}
            </div>
        </section>
    );
}

/** People never see this field, so whoever fills it in is a program. */
export function HiddenField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
    return (
        <div aria-hidden="true" className="absolute -left-[999rem]">
            <label>
                Website
                <input
                    tabIndex={-1}
                    autoComplete="off"
                    value={value}
                    onChange={(event) => onChange(event.target.value)}
                />
            </label>
        </div>
    );
}

interface PromoCodeProps {
    value: string;
    onChange: (code: string) => void;
    onCheck: () => void;
    isChecking: boolean;
    /** The code that the total counts with. */
    used: CheckedCode | null;
    error?: string;
}

export function PromoCode({ value, onChange, onCheck, isChecking, used, error }: PromoCodeProps) {
    const { site } = usePage<SharedProps>().props;

    return (
        <Field
            id="affiliate_code"
            label="Promo code (optional)"
            hint={
                site.has.gift_vouchers ? 'The code of a gift voucher goes on the next page, when you pay.' : undefined
            }
            error={error}
        >
            <Input
                id="affiliate_code"
                className="h-11 bg-white text-base uppercase"
                maxLength={20}
                autoComplete="off"
                autoCapitalize="characters"
                value={value}
                onChange={(event) => onChange(event.target.value.toUpperCase())}
                onBlur={onCheck}
            />
            <p role="status" className="text-sm">
                {isChecking ? 'Checking the code…' : used ? codeText(used) : null}
            </p>
        </Field>
    );
}

export function Row({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-baseline justify-between gap-4">
            <dt>{label}</dt>
            <dd className="tabular-nums">{value}</dd>
        </div>
    );
}

function codeText({ is_known, discount }: CheckedCode): string {
    if (!is_known) {
        return "This code isn't valid, or its promotion has ended. Correct it, or book without it.";
    }

    return discount ? `${formatDiscount(discount)} for each guest.` : 'Thank you. This code gives no discount today.';
}

/** The same sum as `Discount::off` on the server, which checks the total. */
export function discountOn(price: number, discount: Discount | null | undefined): number {
    if (!discount) {
        return 0;
    }

    return discount.kind === 'percent' ? Math.floor((price * discount.amount) / 100) : Math.min(discount.amount, price);
}
