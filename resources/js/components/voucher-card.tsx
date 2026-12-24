import { cn } from 'cn';
import type { ComponentProps, ReactNode } from 'react';
import { IslandChart } from '@/components/island-chart';
import { Input } from '@/components/ui/input';
import { formatPrice } from '@/lib/format';

interface Props {
    company: string;
    amount: number | null;
    forName: string | null;
    message: string | null;
    /** Who gives it. */
    from: string | null;
    /** Gives each voucher islands of its own. */
    seed: string;
    /** The part below the fold, such as the code. */
    children?: ReactNode;
}

/** A gift voucher as someone would hold it: the company's color above, and the code to tear off below. */
export function VoucherCard({ company, amount, forName, message, from, seed, children }: Props) {
    return (
        <div className="overflow-hidden rounded-3xl border border-(--brand-line) bg-white text-base [print-color-adjust:exact]">
            <div className="relative isolate grid gap-8 overflow-hidden bg-primary p-6 text-primary-foreground sm:p-8">
                <IslandChart
                    seed={seed}
                    isOutline
                    className="absolute inset-y-0 right-0 -z-10 w-3/4 opacity-80 [mask-image:linear-gradient(to_bottom,transparent_20%,black_50%)] sm:w-3/5"
                />
                <p className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1 font-bold">
                    <span className="min-w-0 break-words">{company}</span>
                    <span className="font-medium">Gift voucher</span>
                </p>
                <div className="grid gap-1">
                    <p className="text-[clamp(2.75rem,9vw,4.25rem)] leading-none font-bold tracking-[-0.035em] tabular-nums">
                        {amount === null ? '₱' : formatPrice(amount)}
                    </p>
                    <p className="min-h-7 text-lg font-medium break-words">{forName && `For ${forName}`}</p>
                </div>
            </div>
            {(message || from || children) && (
                <div className="grid gap-5 border-t-2 border-dashed border-(--brand-line) p-6 sm:p-8">
                    {(message || from) && (
                        <div className="grid gap-1">
                            {message && <p className="text-lg break-words whitespace-pre-line">{message}</p>}
                            {from && <p className="break-words text-muted-foreground">From {from}</p>}
                        </div>
                    )}
                    {children}
                </div>
            )}
        </div>
    );
}

/** Takes a code in any case, with or without its dashes. */
export function VoucherCodeInput({ className, ...props }: ComponentProps<typeof Input>) {
    return (
        <Input
            maxLength={40}
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            placeholder="ABCD-EFGH-JKLM"
            className={cn('h-12 max-w-sm text-base uppercase tabular-nums placeholder:normal-case', className)}
            {...props}
        />
    );
}
