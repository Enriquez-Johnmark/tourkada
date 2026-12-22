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
import { Textarea } from '@/components/ui/textarea';

export function CancelDeparture({ id, name }: { id: number; name: string }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ reason: '' });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline">
                    Cancel departure
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/departures/${id}/cancellation`, {
                            preserveScroll: true,
                            onSuccess: () => setOpen(false),
                        });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>Cancel {name}?</AlertDialogTitle>
                        <AlertDialogDescription>
                            This can't be undone. The departure stays in your records under Cancelled.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <Field
                        id="reason"
                        label="Reason"
                        hint="Such as weather, safety or too few guests."
                        error={errors.reason}
                    >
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
                        <AlertDialogCancel>Keep departure</AlertDialogCancel>
                        <Button type="submit" variant="destructive" disabled={form.processing}>
                            Cancel departure
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
