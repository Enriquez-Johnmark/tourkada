import { Link, useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';
import type { SharedProps } from '@/types';

export default function TwoStep() {
    const { site } = usePage<SharedProps>().props;
    const form = useForm({ code: '' });

    return (
        <AuthLayout
            title="Enter your code"
            description="Your password is right. Now open the authenticator app on your phone."
        >
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/two-step', { onError: () => form.reset() });
                }}
            >
                <Field
                    id="code"
                    label="Code"
                    hint="6 digits. No phone? Enter one of your recovery codes."
                    error={form.errors.code}
                >
                    <Input
                        id="code"
                        autoComplete="one-time-code"
                        autoCapitalize="characters"
                        spellCheck={false}
                        autoFocus
                        required
                        maxLength={20}
                        aria-invalid={form.errors.code ? true : undefined}
                        className="tabular-nums"
                        value={form.data.code}
                        onChange={(event) => form.setData('code', event.target.value)}
                    />
                </Field>
                <Button type="submit" disabled={form.processing}>
                    Sign in
                </Button>
                <p className="text-sm text-muted-foreground">
                    Lost your phone and your recovery codes? Ask{' '}
                    {site.is_platform ? 'someone else on the team' : 'another Admin'} to reset your two-step sign-in, or{' '}
                    <Link href="/login" className="text-foreground underline underline-offset-4">
                        start again
                    </Link>
                    .
                </p>
            </form>
        </AuthLayout>
    );
}
