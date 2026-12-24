import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import type { ListedBooking } from '@/components/check-in-booking';
import { Field } from '@/components/field';
import { MoneyInput } from '@/components/money-input';
import { ReasonButton } from '@/components/reason-button';
import { Button } from '@/components/ui/button';
import { formatPesos } from '@/lib/format';
import { useMarks } from '@/lib/marks';
import type { SharedProps } from '@/types';

interface Props {
    booking: ListedBooking;
    /** What is left after the cash on this phone. */
    left: number;
    isOpen: boolean;
    canExcept: boolean;
}

/** What a booking still has to pay, and the cash a guide gets for it. */
export function CheckInBalance({ booking, left, isOpen, canExcept }: Props) {
    const userId = usePage<SharedProps>().props.auth?.user.id ?? 0;
    const marks = useMarks(userId);
    const [saved, setSaved] = useState(0);
    const [isTyping, setIsTyping] = useState(false);
    const problem = marks.refusedCash[booking.id];
    const reason = booking.balance?.exception_reason;
    const waiting = booking.balance?.waiting_centavos ?? 0;

    if (left <= 0) {
        return problem || saved > 0 ? <Outcome problem={problem} saved={saved} /> : null;
    }

    return (
        <div className="grid gap-3 rounded-lg border-2 border-foreground bg-card px-4 py-4">
            <div>
                <p className="text-lg font-semibold tabular-nums">{formatPesos(left)} left to pay</p>
                {reason ? (
                    <p className="break-words">They can join. A Manager says: {reason}</p>
                ) : (
                    <p>They can join once it is paid.</p>
                )}
                {waiting > 0 && (
                    <p>They say they sent {formatPesos(waiting)}. It counts when the office has accepted it.</p>
                )}
            </div>
            <Outcome problem={problem} saved={saved} />
            {isOpen && isTyping && (
                <CashForm
                    id={`cash-${booking.id}`}
                    left={left}
                    onCancel={() => setIsTyping(false)}
                    onSave={(amount) => {
                        marks.addCash(booking.id, amount);
                        setSaved(amount);
                        setIsTyping(false);
                    }}
                />
            )}
            {!isTyping && (isOpen || canExcept) && (
                <div className="flex flex-wrap gap-3">
                    {isOpen && (
                        <Button
                            type="button"
                            variant="outline"
                            className="h-12 px-5 text-base"
                            aria-label={`They pay in cash: booking ${booking.reference}`}
                            onClick={() => setIsTyping(true)}
                        >
                            They pay in cash
                        </Button>
                    )}
                    {canExcept && !reason && (
                        <ReasonButton
                            label="Let them join anyway"
                            name={`booking ${booking.reference}`}
                            title={`Let booking ${booking.reference} join without paying?`}
                            description={`The ${formatPesos(left)} stays on the booking, so you can ask for it later.`}
                            hint="Such as a company that pays next week."
                            keep="Not now"
                            href={`/bookings/${booking.id}/balance-exception`}
                            isSafe
                            className="h-12 px-5 text-base"
                        />
                    )}
                </div>
            )}
        </div>
    );
}

interface CashFormProps {
    id: string;
    left: number;
    onSave: (centavos: number) => void;
    onCancel: () => void;
}

function CashForm({ id, left, onSave, onCancel }: CashFormProps) {
    const [amount, setAmount] = useState<number | null>(left);
    const [error, setError] = useState<string>();

    return (
        <form
            className="grid gap-3 sm:max-w-md"
            noValidate
            onSubmit={(event) => {
                event.preventDefault();

                if (!amount) {
                    setError('Type how much you got.');
                } else if (amount > left) {
                    setError(`Only ${formatPesos(left)} is left to pay.`);
                } else {
                    onSave(amount);
                }
            }}
        >
            <Field
                id={id}
                label="Cash in your hand"
                hint="Count it first. It can’t be changed after you save it."
                error={error}
            >
                <MoneyInput
                    id={id}
                    className="h-12 text-lg"
                    centavos={amount}
                    onCentavosChange={setAmount}
                    aria-invalid={error ? true : undefined}
                    autoFocus
                />
            </Field>
            <div className="flex flex-wrap gap-3">
                <Button type="submit" className="h-12 px-5 text-base">
                    Save the money
                </Button>
                <Button type="button" variant="outline" className="h-12 px-5 text-base" onClick={onCancel}>
                    Back
                </Button>
            </div>
        </form>
    );
}

function Outcome({ problem, saved }: { problem: string | undefined; saved: number }) {
    if (problem) {
        return (
            <p role="alert" className="font-medium text-destructive">
                {problem}
            </p>
        );
    }

    return saved > 0 ? (
        <p role="status" className="font-medium">
            You took {formatPesos(saved)} in cash.
        </p>
    ) : null;
}
