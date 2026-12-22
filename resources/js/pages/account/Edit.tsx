import { Link, useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { roleNames } from '@/lib/format';
import type { Auth, SharedProps } from '@/types';

export default function Edit() {
    const { auth } = usePage<SharedProps>().props;

    if (!auth) {
        return null;
    }

    return (
        <PortalLayout title="Your account">
            <NameForm user={auth.user} />
            <PasswordForm email={auth.user.email} />
            <div className="border-t pt-6">
                <Section title="Two-step sign-in">
                    <p className="text-sm text-muted-foreground">
                        A code from an app on your phone, asked for after your password. It keeps others out even when
                        they know your password.
                    </p>
                    <div>
                        <Button variant="outline" asChild>
                            <Link href="/account/two-step">Two-step sign-in</Link>
                        </Button>
                    </div>
                </Section>
            </div>
        </PortalLayout>
    );
}

function NameForm({ user }: { user: Auth['user'] }) {
    const form = useForm({ name: user.name });

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/account', { preserveScroll: true });
            }}
        >
            <Section title="You">
                <Pair>
                    <Field id="name" label="Name" error={form.errors.name}>
                        <Input
                            id="name"
                            autoComplete="name"
                            required
                            maxLength={255}
                            aria-invalid={form.errors.name ? true : undefined}
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </Field>
                </Pair>
                <p className="text-sm text-muted-foreground">
                    You sign in as {user.email}. Your role is {roleNames[user.role]}.
                    {user.role !== 'platform_admin' && ' An Admin can change these.'}
                </p>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save name
                    </Button>
                </div>
            </Section>
        </form>
    );
}

function PasswordForm({ email }: { email: string }) {
    const form = useForm({ current_password: '', password: '', password_confirmation: '' });
    const fields = [
        { name: 'current_password', label: 'Current password', autoComplete: 'current-password' },
        { name: 'password', label: 'New password', autoComplete: 'new-password', hint: 'At least 12 characters.' },
        { name: 'password_confirmation', label: 'Repeat new password', autoComplete: 'new-password' },
    ] as const;

    return (
        <form
            className="border-t pt-6"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/account/password', { preserveScroll: true, onFinish: () => form.reset() });
            }}
        >
            <Section title="Password">
                {/* Password managers save the new password under this address... */}
                <input type="email" autoComplete="username" value={email} readOnly hidden />
                <div className="grid max-w-sm gap-5">
                    {fields.map((field) => (
                        <Field
                            key={field.name}
                            id={field.name}
                            label={field.label}
                            hint={'hint' in field ? field.hint : undefined}
                            error={form.errors[field.name]}
                        >
                            <Input
                                id={field.name}
                                type="password"
                                autoComplete={field.autoComplete}
                                required
                                aria-invalid={form.errors[field.name] ? true : undefined}
                                value={form.data[field.name]}
                                onChange={(event) => form.setData(field.name, event.target.value)}
                            />
                        </Field>
                    ))}
                </div>
                <p className="text-sm text-muted-foreground">Your other devices are signed out when you change it.</p>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Change password
                    </Button>
                </div>
            </Section>
        </form>
    );
}
