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

interface Props {
    label: string;
    title: string;
    description: string;
    hint: string;
    /** The button that closes the dialog without doing anything. */
    keep: string;
    href: string;
    /** Says which record the button is for, when a page has several. */
    name?: string;
    /** For something that takes nothing away. */
    isSafe?: boolean;
    className?: string;
}

/** Cancel or override something, with a reason that is kept. */
export function ReasonButton({ label, title, description, hint, keep, href, name, isSafe = false, className }: Props) {
    const [open, setOpen] = useState(false);
    const form = useForm({ reason: '' });
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline" className={className} aria-label={name && `${label}: ${name}`}>
                    {label}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <form
                    className="grid gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(href, {
                            preserveScroll: true,
                            onSuccess: () => setOpen(false),
                        });
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>{title}</AlertDialogTitle>
                        <AlertDialogDescription>{description}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <Field id="reason" label="Reason" hint={hint} error={errors.reason}>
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
                        <Button type="submit" variant={isSafe ? 'default' : 'destructive'} disabled={form.processing}>
                            {label}
                        </Button>
                    </AlertDialogFooter>
                </form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
