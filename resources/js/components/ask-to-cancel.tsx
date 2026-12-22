import { useForm } from '@inertiajs/react';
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
import { Checkbox } from '@/components/ui/checkbox';
import { Textarea } from '@/components/ui/textarea';
import { formatPesos } from '@/lib/format';

interface Props {
    href: string;
    guests: { id: number; name: string }[];
    /** What each guest owes when they ask today. */
    fees: Record<string, number>;
}

/** Ask the company to cancel a confirmed booking, or some of its guests. */
export function AskToCancel({ href, guests, fees }: Props) {
    const [open, setOpen] = useState(false);
    const form = useForm({ guest_ids: guests.map((guest) => guest.id), reason: '' });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const total = data.guest_ids.reduce((sum, id) => sum + (fees[id] ?? 0), 0);

    return (
        <AlertDialog
            open={open}
            onOpenChange={(isOpen) => {
                setOpen(isOpen);

                if (isOpen) {
                    form.clearErrors();
                    setData({ guest_ids: guests.map((guest) => guest.id), reason: '' });
                }
            }}
        >
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline">
                    Ask to cancel
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent className="max-h-[90svh] overflow-y-auto">
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(href, { preserveScroll: true, onSuccess: () => setOpen(false) });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>Who is not coming?</AlertDialogTitle>
                        <AlertDialogDescription>
                            The company cancels them after it reads your request. The fee counts from today, however
                            long that takes.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <fieldset className="grid">
                        <legend className="sr-only">Guests to cancel</legend>
                        {guests.map((guest) => (
                            <label key={guest.id} className="flex min-h-11 items-center gap-3 text-sm">
                                <Checkbox
                                    checked={data.guest_ids.includes(guest.id)}
                                    onCheckedChange={(checked) =>
                                        setData(
                                            'guest_ids',
                                            checked === true
                                                ? [...data.guest_ids, guest.id]
                                                : data.guest_ids.filter((id) => id !== guest.id),
                                        )
                                    }
                                />
                                <span className="min-w-0 flex-1 break-words">{guest.name}</span>
                                <span className="text-muted-foreground tabular-nums">
                                    {formatPesos(fees[guest.id] ?? 0)}
                                </span>
                            </label>
                        ))}
                        <FieldError message={errors.guest_ids} />
                    </fieldset>
                    <p aria-live="polite" className="text-sm font-medium">
                        Cancellation fee {formatPesos(total)}
                    </p>
                    <Field id="cancel_reason" label="Reason" error={errors.reason}>
                        <Textarea
                            id="cancel_reason"
                            rows={2}
                            maxLength={500}
                            required
                            aria-invalid={errors.reason ? true : undefined}
                            value={data.reason}
                            onChange={(event) => setData('reason', event.target.value)}
                        />
                    </Field>
                    <FieldError message={errors.status} />
                    <AlertDialogFooter>
                        <AlertDialogCancel>Keep booking</AlertDialogCancel>
                        <Button type="submit" disabled={form.processing || data.guest_ids.length === 0}>
                            Send request
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
