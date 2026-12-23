import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { RadioChoice } from '@/components/radio-choice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { EmailAccount } from '@/types';

const GMAIL = 'smtp.gmail.com';

interface Props {
    account: EmailAccount | null;
    /** Who emails come from without an email service, such as "Red Carabao <hello@tourkada.com>". */
    sender: string;
    /** Who gets the test email. */
    tester: string;
    ports: number[];
}

export default function Email({ account, sender, tester, ports }: Props) {
    const [isChanging, setChanging] = useState(false);

    return (
        <PortalLayout
            title="Your email service"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            {account && !isChanging ? (
                <Status account={account} tester={tester} onChange={() => setChanging(true)} />
            ) : (
                <>
                    <p className="max-w-prose">
                        {account
                            ? 'Enter the new details. The ones you have stay until the new ones work.'
                            : `Guests get emails from ${sender}. You can send them from your own address instead.`}
                    </p>
                    <Details
                        account={account}
                        tester={tester}
                        ports={ports}
                        onDone={() => setChanging(false)}
                        onCancel={account ? () => setChanging(false) : undefined}
                    />
                </>
            )}
        </PortalLayout>
    );
}

function Status({ account, tester, onChange }: { account: EmailAccount; tester: string; onChange: () => void }) {
    const [isBusy, setBusy] = useState(false);
    const [error, setError] = useState<string>();
    const visit = {
        preserveScroll: true,
        onStart: () => {
            setBusy(true);
            setError(undefined);
        },
        onFinish: () => setBusy(false),
        onError: (errors: Record<string, string>) => setError(errors.status),
    };
    const isWaiting = !account.confirmed_at;

    return (
        <Section title={isWaiting ? 'One last step' : 'Emails to guests'}>
            {isWaiting ? (
                <div className="grid gap-1">
                    <p className="font-medium">We sent a test email to {tester}. Did it arrive?</p>
                    <p className="max-w-prose text-sm text-muted-foreground">
                        It can take a minute. Look in your spam folder too. Until you say yes, guests' emails come from
                        Tourkada's address.
                    </p>
                </div>
            ) : (
                <div className="grid gap-1 text-sm">
                    <p className="flex flex-wrap items-center gap-2 font-medium break-all">
                        {account.address}
                        <Badge variant={account.problem ? 'outline' : 'secondary'}>
                            {account.problem ? 'Not working' : 'In use'}
                        </Badge>
                    </p>
                    <p className="text-muted-foreground">Through {account.server}</p>
                </div>
            )}
            {account.problem && (
                <p role="alert" className="max-w-prose text-sm text-destructive">
                    {account.problem} Guests still get their emails, from Tourkada's address.
                </p>
            )}
            <FieldError message={error} />
            <div className="flex flex-wrap gap-2">
                {isWaiting && (
                    <Button type="button" disabled={isBusy} onClick={() => router.put('/settings/email', {}, visit)}>
                        Yes, use it for guests
                    </Button>
                )}
                <Button
                    type="button"
                    variant="outline"
                    disabled={isBusy}
                    onClick={() => router.post('/settings/email/tests', {}, visit)}
                >
                    {isWaiting ? 'Send it again' : 'Send a test email'}
                </Button>
                <Button type="button" variant="outline" disabled={isBusy} onClick={onChange}>
                    Change
                </Button>
                <ConfirmButton
                    label="Stop"
                    title="Stop using your email service?"
                    description="Guests' emails come from Tourkada's address again. To start again, you enter the details again."
                    href="/settings/email"
                    method="delete"
                />
            </div>
        </Section>
    );
}

interface DetailsProps {
    account: EmailAccount | null;
    tester: string;
    ports: number[];
    onDone: () => void;
    onCancel?: () => void;
}

function Details({ account, tester, ports, onDone, onCancel }: DetailsProps) {
    const [isGmail, setGmail] = useState(!account || account.server === GMAIL);
    const form = useForm({
        address: account?.address ?? '',
        server: account?.server ?? '',
        port: account?.port ?? ports[0],
        username: account?.username ?? '',
        password: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    form.transform((details) =>
        isGmail ? { ...details, server: GMAIL, port: ports[0], username: details.address } : details,
    );

    const bind = (name: 'address' | 'server' | 'username' | 'password') => ({
        id: name,
        value: data[name],
        maxLength: 200,
        spellCheck: false,
        autoComplete: 'off',
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/settings/email', { onSuccess: onDone, onError: focusFirstError });
            }}
        >
            <Section title="Your email">
                <div role="radiogroup" aria-label="Your email provider">
                    <RadioChoice name="provider" title="Gmail" checked={isGmail} onSelect={() => setGmail(true)}>
                        Also with your own domain at Google.
                    </RadioChoice>
                    <RadioChoice
                        name="provider"
                        title="Another provider"
                        checked={!isGmail}
                        onSelect={() => setGmail(false)}
                    >
                        Your provider's help pages call these the SMTP settings.
                    </RadioChoice>
                </div>
                <Field id="address" label="Send emails from" error={errors.address}>
                    <Input {...bind('address')} type="email" required />
                </Field>
                {!isGmail && (
                    <>
                        <Pair>
                            <Field id="server" label="Server" hint="Such as smtp.example.com" error={errors.server}>
                                <Input {...bind('server')} required />
                            </Field>
                            <Field
                                id="port"
                                label="Port"
                                hint={`Try ${ports[0]} first, then ${ports[1]}.`}
                                error={errors.port}
                            >
                                <Input
                                    id="port"
                                    inputMode="numeric"
                                    required
                                    maxLength={5}
                                    aria-invalid={errors.port ? true : undefined}
                                    value={data.port || ''}
                                    onChange={(event) => setData('port', Number(event.target.value) || 0)}
                                />
                            </Field>
                        </Pair>
                        <Field
                            id="username"
                            label="User name (optional)"
                            hint="Leave blank if it is the email address."
                            error={errors.username}
                        >
                            <Input {...bind('username')} />
                        </Field>
                    </>
                )}
                <Field
                    id="password"
                    label={isGmail ? 'App password' : 'Password'}
                    hint={
                        isGmail
                            ? 'Not your usual password. In your Google account, search for "App passwords" and make one. It has 16 letters. We store it encrypted, and never show it again.'
                            : 'We store it encrypted, and never show it again.'
                    }
                    error={errors.password}
                >
                    <Input {...bind('password')} type="password" required />
                </Field>
                {isGmail && <FieldError message={errors.server} />}
            </Section>
            <div className="grid gap-3">
                <FieldError message={errors.status} />
                <div className="flex flex-wrap items-center gap-3">
                    <Button type="submit" disabled={form.processing}>
                        {form.processing ? 'Sending a test email…' : 'Save and send a test email'}
                    </Button>
                    {onCancel && (
                        <Button type="button" variant="outline" onClick={onCancel}>
                            Cancel
                        </Button>
                    )}
                    <p className="text-sm text-muted-foreground">It goes to {tester}.</p>
                </div>
            </div>
        </form>
    );
}
