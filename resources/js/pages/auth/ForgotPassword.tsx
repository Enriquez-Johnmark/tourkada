import { Link, useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function ForgotPassword() {
    const form = useForm({ email: '' });

    return (
        <AuthLayout
            title="Forgot your password?"
            description="Enter your email and we'll send you a link to choose a new one."
        >
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/forgot-password');
                }}
            >
                <Field id="email" label="Email" error={form.errors.email}>
                    <Input
                        id="email"
                        type="email"
                        autoComplete="username"
                        autoFocus
                        required
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />
                </Field>
                <Button type="submit" disabled={form.processing}>
                    Send link
                </Button>
                <Link href="/login" className="text-sm text-primary underline-offset-4 hover:underline">
                    Back to sign in
                </Link>
            </form>
        </AuthLayout>
    );
}
