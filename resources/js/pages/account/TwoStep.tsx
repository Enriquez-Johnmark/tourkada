import { Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';

interface Props {
    /** What an authenticator app needs, until it is set up. */
    setup: { qr_code: string; key: string } | null;
    /** The person's role doesn't let them do without it. */
    is_required: boolean;
    codes_left: number;
}

export default function TwoStep({ setup, is_required, codes_left }: Props) {
    const { recovery_codes } = usePage().flash;
    const newCodes = Array.isArray(recovery_codes) ? recovery_codes.map(String) : null;

    return (
        <PortalLayout
            title="Two-step sign-in"
            actions={
                !(setup && is_required) && (
                    <Button variant="outline" asChild>
                        <Link href="/account">Back to your account</Link>
                    </Button>
                )
            }
        >
            {setup && <SetUp setup={setup} isRequired={is_required} />}
            {newCodes && <NewCodes codes={newCodes} />}
            {!setup && !newCodes && (
                <>
                    <p>
                        It is on. Each time you sign in, you enter your password and then a code from your authenticator
                        app.
                    </p>
                    <PasswordAction
                        title="Recovery codes"
                        text={`You have ${plural(codes_left, 'recovery code')} left. Each one replaces the app once, for when you don't have your phone. New codes stop the old ones.`}
                        label="Make new codes"
                        method="post"
                        href="/account/recovery-codes"
                    />
                    {!is_required && (
                        <PasswordAction
                            title="Turn it off"
                            text="Your password alone will sign you in again."
                            label="Turn off two-step sign-in"
                            method="delete"
                            href="/account/two-step"
                        />
                    )}
                </>
            )}
        </PortalLayout>
    );
}

function SetUp({ setup, isRequired }: { setup: { qr_code: string; key: string }; isRequired: boolean }) {
    const form = useForm({ code: '' });

    return (
        <>
            <p className="max-w-prose">
                {isRequired
                    ? 'Your role can reach everything, so a password alone is not enough. Set this up once to go on.'
                    : 'After this, signing in takes your password and a code from your phone.'}
            </p>
            <Section title="1. Add it to an app">
                <p className="max-w-prose text-sm">
                    Open an authenticator app, such as Google Authenticator, Microsoft Authenticator or 1Password, and
                    scan this picture. On this phone? Copy the setup key into the app instead.
                </p>
                <img
                    src={`data:image/svg+xml;utf8,${encodeURIComponent(setup.qr_code)}`}
                    alt="QR code with your setup key"
                    className="size-52 rounded-md border bg-white p-2"
                />
                <div className="grid gap-1 text-sm">
                    <p className="font-medium">Setup key</p>
                    <p className="font-mono break-words select-all">{setup.key.match(/.{1,4}/g)?.join(' ')}</p>
                </div>
            </Section>
            <form
                className="border-t pt-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/account/two-step', { onError: () => form.reset() });
                }}
            >
                <Section title="2. Enter the first code">
                    <div className="max-w-sm">
                        <Field id="code" label="Code" hint="The 6 digits that the app shows." error={form.errors.code}>
                            <Input
                                id="code"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                required
                                maxLength={20}
                                aria-invalid={form.errors.code ? true : undefined}
                                className="tabular-nums"
                                value={form.data.code}
                                onChange={(event) => form.setData('code', event.target.value)}
                            />
                        </Field>
                    </div>
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Turn on two-step sign-in
                        </Button>
                    </div>
                </Section>
            </form>
        </>
    );
}

function NewCodes({ codes }: { codes: string[] }) {
    const [copied, setCopied] = useState(false);

    return (
        <section className="grid gap-4">
            <h2 className="text-lg font-semibold">Save your recovery codes</h2>
            <p className="max-w-prose">
                Two-step sign-in is on. Keep these codes somewhere safe that isn't your phone. Each one signs you in
                once if you lose it. They are shown only now.
            </p>
            <ul className="grid max-w-sm grid-cols-2 gap-x-6 gap-y-2 rounded-lg border bg-card p-4 font-mono tabular-nums">
                {codes.map((code) => (
                    <li key={code}>
                        {code.slice(0, 5)}-{code.slice(5)}
                    </li>
                ))}
            </ul>
            <div className="flex flex-wrap items-center gap-2">
                <Button
                    type="button"
                    variant="outline"
                    onClick={async () => {
                        await navigator.clipboard.writeText(codes.join('\n'));
                        setCopied(true);
                    }}
                >
                    Copy codes
                </Button>
                <Button asChild>
                    <Link href="/portal">I saved them</Link>
                </Button>
                <span role="status" className="text-sm">
                    {copied && 'Copied.'}
                </span>
            </div>
        </section>
    );
}

interface ActionProps {
    title: string;
    text: string;
    label: string;
    method: 'post' | 'delete';
    href: string;
}

/** Something that needs the current password, in case someone else is at this computer. */
function PasswordAction({ title, text, label, method, href }: ActionProps) {
    const form = useForm({ current_password: '' });
    const id = `password-${method}`;

    return (
        <form
            className="border-t pt-6"
            onSubmit={(event) => {
                event.preventDefault();
                form.submit(method, href, { onFinish: () => form.reset() });
            }}
        >
            <Section title={title}>
                <p className="max-w-prose text-sm text-muted-foreground">{text}</p>
                <div className="max-w-sm">
                    <Field id={id} label="Current password" error={form.errors.current_password}>
                        <Input
                            id={id}
                            type="password"
                            autoComplete="current-password"
                            required
                            aria-invalid={form.errors.current_password ? true : undefined}
                            value={form.data.current_password}
                            onChange={(event) => form.setData('current_password', event.target.value)}
                        />
                    </Field>
                </div>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        {label}
                    </Button>
                </div>
            </Section>
        </form>
    );
}
