import { router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field, FieldError } from '@/components/field';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { formatPesos } from '@/lib/format';

/** What the server worked out for a cancellation, for each guest's ID. */
export interface CancellationFees {
    fees: Record<string, number>;
    today: string;
    booked_on: string;
}

interface Props extends CancellationFees {
    label: string;
    title: string;
    description: string;
    /** The button that closes the dialog without doing anything. */
    keep: string;
    href: string;
    guestIds: number[];
    /** Says which guest the button is for. */
    name?: string;
}

/** Cancel guests, after showing what it costs them. */
export function CancelButton({ label, title, description, keep, href, guestIds, name, fees, today, booked_on }: Props) {
    const [open, setOpen] = useState(false);
    const [counting, setCounting] = useState(false);
    const form = useForm({ asked_on: today, reason: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const total = guestIds.reduce((sum, id) => sum + (fees[id] ?? 0), 0);

    /** The server has the only calculation, so the amount shown is the amount kept. */
    const askFor = (day: string) => {
        form.setData('asked_on', day);

        if (day >= booked_on && day <= today) {
            router.reload({
                only: ['fees'],
                data: { asked_on: day },
                preserveUrl: true,
                onStart: () => setCounting(true),
                onFinish: () => setCounting(false),
            });
        }
    };

    return (
        <AlertDialog
            open={open}
            onOpenChange={(isOpen) => {
                setOpen(isOpen);

                if (isOpen) {
                    form.clearErrors();
                    askFor(today);
                }
            }}
        >
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline" aria-label={name && `${label}: ${name}`}>
                    {label}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(href, { preserveScroll: true, onSuccess: () => setOpen(false) });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>{title}</AlertDialogTitle>
                        <AlertDialogDescription>{description}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <Field
                        id="asked_on"
                        label="Day the guest asked"
                        hint="The fee counts from this day."
                        error={errors.asked_on}
                    >
                        <Input
                            id="asked_on"
                            type="date"
                            required
                            min={booked_on}
                            max={today}
                            aria-invalid={errors.asked_on ? true : undefined}
                            value={form.data.asked_on}
                            onChange={(event) => askFor(event.target.value)}
                        />
                    </Field>
                    <p role="status" className="text-sm">
                        Cancellation fee:{' '}
                        <strong className="tabular-nums">{counting ? '…' : formatPesos(total)}</strong>
                    </p>
                    <Field id="reason" label="Reason" hint="What the guest told you." error={errors.reason}>
                        <Textarea
                            id="reason"
                            rows={3}
                            maxLength={500}
                            required
                            aria-invalid={errors.reason ? true : undefined}
                            value={form.data.reason}
                            onChange={(event) => form.setData('reason', event.target.value)}
                        />
                    </Field>
                    <FieldError message={errors.status} />
                    <AlertDialogFooter>
                        <AlertDialogCancel>{keep}</AlertDialogCancel>
                        <Button type="submit" variant="destructive" disabled={form.processing || counting}>
                            {label}
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
