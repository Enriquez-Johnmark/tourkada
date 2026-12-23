import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Notice } from '@/types';

export default function Notices({ shown }: { shown: Notice[] }) {
    const form = useForm({ body: '', shows_until: '' });

    return (
        <PortalLayout
            title="Notices"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/companies">Back to companies</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                Everyone at every company sees a notice at the top of each page, from now until the moment you choose.
            </p>

            {shown.length > 0 && (
                <ul className="divide-y rounded-lg border bg-card">
                    {shown.map(({ id, body, shows_until }) => (
                        <li key={id} className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3">
                            <div className="grid max-w-prose gap-1">
                                <p className="whitespace-pre-line break-words">{body}</p>
                                <p className="text-sm text-muted-foreground">Until {formatDateTime(shows_until)}</p>
                            </div>
                            <ConfirmButton
                                label="Remove"
                                title="Remove this notice?"
                                description="Nobody sees it any more."
                                href={`/notices/${id}`}
                                method="delete"
                            />
                        </li>
                    ))}
                </ul>
            )}

            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/notices', {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => form.reset(),
                    });
                }}
            >
                <Section title="Add a notice">
                    <Field
                        id="body"
                        label="Notice"
                        hint="Say what happens, when, and what people should do."
                        error={form.errors.body}
                    >
                        <Textarea
                            id="body"
                            required
                            maxLength={500}
                            rows={3}
                            aria-invalid={form.errors.body ? true : undefined}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                    </Field>
                    <Field id="shows_until" label="Show until" hint="Philippine time." error={form.errors.shows_until}>
                        <Input
                            id="shows_until"
                            type="datetime-local"
                            required
                            className="sm:max-w-64"
                            aria-invalid={form.errors.shows_until ? true : undefined}
                            value={form.data.shows_until}
                            onChange={(event) => form.setData('shows_until', event.target.value)}
                        />
                    </Field>
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Show to everyone
                        </Button>
                    </div>
                </Section>
            </form>
        </PortalLayout>
    );
}
