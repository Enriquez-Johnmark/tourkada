import { Link, useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';
import type { SharedProps } from '@/types';

/** Ask for a code, then type it. */
export default function FindConversation() {
    const { flash } = usePage<SharedProps>();
    const ask = useForm({ reference: '', email: '' });
    const form = useForm({ code: '' });
    const wasSent = flash.code_sent === true || form.data.code !== '';

    return (
        <SitePage
            title="Open your conversation"
            intro="The button in our email opens it at once. A code works too."
            back={{ href: '/contact', label: 'Contact us' }}
        >
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16">
                <form
                    className="grid max-w-md content-start gap-6"
                    onSubmit={(event) => {
                        event.preventDefault();
                        ask.post('/conversation/code', {
                            preserveScroll: true,
                            preserveState: true,
                            onError: focusFirstError,
                        });
                    }}
                >
                    <Field
                        id="reference"
                        label="Reference"
                        hint="It is in every email about your conversation."
                        error={ask.errors.reference ?? (ask.errors as Record<string, string | undefined>).code}
                    >
                        <Input
                            id="reference"
                            className="h-12 font-display text-xl font-bold tracking-[0.06em] uppercase"
                            required
                            maxLength={20}
                            autoComplete="off"
                            autoCapitalize="characters"
                            spellCheck={false}
                            aria-invalid={ask.errors.reference ? true : undefined}
                            value={ask.data.reference}
                            onChange={(event) => ask.setData('reference', event.target.value.toUpperCase())}
                        />
                    </Field>
                    <Field id="email" label="Email address you wrote from" error={ask.errors.email}>
                        <Input
                            id="email"
                            type="email"
                            className="h-12 text-base"
                            required
                            maxLength={255}
                            autoComplete="email"
                            aria-invalid={ask.errors.email ? true : undefined}
                            value={ask.data.email}
                            onChange={(event) => ask.setData('email', event.target.value)}
                        />
                    </Field>
                    <Button
                        type="submit"
                        variant={wasSent ? 'outline' : 'default'}
                        className="h-12 w-fit px-6 text-base"
                        disabled={ask.processing}
                    >
                        {wasSent ? 'Send another code' : 'Email me a code'}
                    </Button>
                    <p>
                        Lost your reference?{' '}
                        <Link href="/contact" className="font-medium text-primary underline underline-offset-4">
                            Write a new message
                        </Link>
                    </p>
                </form>
                <form
                    className="grid content-start gap-4 rounded-3xl bg-(--brand-panel) p-6"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put('/conversation/code', { onError: focusFirstError });
                    }}
                >
                    <h2 className="text-2xl font-bold tracking-tight">Enter your code</h2>
                    <p role="status">
                        {flash.code_sent === true
                            ? 'If the reference and address match, a code is on its way. It works for 10 minutes. Look in your spam folder too.'
                            : 'We email you a code of six numbers.'}
                    </p>
                    <Field id="code" label="Code from the email" error={form.errors.code}>
                        <Input
                            id="code"
                            className="h-12 bg-white font-display text-xl font-bold tracking-[0.2em] tabular-nums"
                            required
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            maxLength={7}
                            aria-invalid={form.errors.code ? true : undefined}
                            value={form.data.code}
                            onChange={(event) => form.setData('code', event.target.value)}
                        />
                    </Field>
                    <Button
                        type="submit"
                        variant={wasSent ? 'default' : 'outline'}
                        className="h-12 text-base"
                        disabled={form.processing}
                    >
                        Open my conversation
                    </Button>
                </form>
            </div>
        </SitePage>
    );
}
