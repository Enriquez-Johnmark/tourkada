import { Link, useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    return (
        <AuthLayout title="Sign in" description="For Red Carabao staff.">
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/login', { onFinish: () => form.reset('password') });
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
                <Field id="password" label="Password" error={form.errors.password}>
                    <Input
                        id="password"
                        type="password"
                        autoComplete="current-password"
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />
                </Field>
                <div className="flex items-center justify-between gap-4">
                    <Label className="font-normal">
                        <Checkbox
                            checked={form.data.remember}
                            onCheckedChange={(checked) => form.setData('remember', checked === true)}
                        />
                        Keep me signed in
                    </Label>
                    <Link href="/forgot-password" className="text-sm text-primary underline-offset-4 hover:underline">
                        Forgot password?
                    </Link>
                </div>
                <Button type="submit" disabled={form.processing}>
                    Sign in
                </Button>
            </form>
        </AuthLayout>
    );
}
