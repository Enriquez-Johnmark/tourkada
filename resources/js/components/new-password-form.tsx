import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface Props {
    action: string;
    email: string;
    token?: string;
    submitLabel: string;
}

export function NewPasswordForm({ action, email, token, submitLabel }: Props) {
    const form = useForm({ email, token: token ?? '', password: '', password_confirmation: '' });

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action, { onError: () => form.reset('password', 'password_confirmation') });
            }}
        >
            <Field id="email" label="Email" error={form.errors.email}>
                <Input id="email" type="email" autoComplete="username" readOnly value={form.data.email} />
            </Field>
            <Field id="password" label="New password" hint="At least 12 characters." error={form.errors.password}>
                <Input
                    id="password"
                    type="password"
                    autoComplete="new-password"
                    autoFocus
                    required
                    minLength={12}
                    value={form.data.password}
                    onChange={(event) => form.setData('password', event.target.value)}
                />
            </Field>
            <Field id="password_confirmation" label="Repeat new password">
                <Input
                    id="password_confirmation"
                    type="password"
                    autoComplete="new-password"
                    required
                    value={form.data.password_confirmation}
                    onChange={(event) => form.setData('password_confirmation', event.target.value)}
                />
            </Field>
            <Button type="submit" disabled={form.processing}>
                {submitLabel}
            </Button>
        </form>
    );
}
