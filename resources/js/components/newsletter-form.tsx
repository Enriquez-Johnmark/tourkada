import { useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { focusFirstError } from '@/lib/forms';
import type { Newsletter } from '@/types';

const MOST_TRIPS = 6;

interface Props {
    newsletter?: Newsletter;
    /** The trips on the site. */
    packages: { id: number; title: string }[];
}

export function NewsletterForm({ newsletter, packages }: Props) {
    const form = useForm({
        subject: newsletter?.subject ?? '',
        body: newsletter?.body ?? '',
        package_ids: newsletter?.package_ids ?? [],
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const tripError = Object.entries(errors).find(([key]) => key.startsWith('package_ids'))?.[1];

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                const options = { preserveScroll: true, onError: focusFirstError };

                if (newsletter) {
                    form.put(`/newsletters/${newsletter.id}`, options);
                } else {
                    form.post('/newsletters', options);
                }
            }}
        >
            <Section title="The email">
                <Field id="subject" label="Subject" error={errors.subject}>
                    <Input
                        id="subject"
                        required
                        maxLength={150}
                        aria-invalid={errors.subject ? true : undefined}
                        value={data.subject}
                        onChange={(event) => setData('subject', event.target.value)}
                    />
                </Field>
                <Field
                    id="body"
                    label="Text"
                    hint="Leave an empty line between paragraphs. Your name, address and a link to stop the news are added."
                    error={errors.body}
                >
                    <Textarea
                        id="body"
                        required
                        rows={12}
                        maxLength={10_000}
                        aria-invalid={errors.body ? true : undefined}
                        value={data.body}
                        onChange={(event) => setData('body', event.target.value)}
                    />
                </Field>
            </Section>
            {packages.length > 0 && (
                <Section title="Trips to show">
                    <p className="text-sm text-muted-foreground">
                        Optional, {MOST_TRIPS} at most. Each appears under the text with its price and a link.
                    </p>
                    <div>
                        {packages.map(({ id, title }) => {
                            const isChosen = data.package_ids.includes(id);

                            return (
                                <label key={id} className="flex min-h-11 items-center gap-3 text-sm">
                                    <Checkbox
                                        checked={isChosen}
                                        disabled={!isChosen && data.package_ids.length >= MOST_TRIPS}
                                        onCheckedChange={(checked) =>
                                            setData(
                                                'package_ids',
                                                checked === true
                                                    ? [...data.package_ids, id]
                                                    : data.package_ids.filter((chosen) => chosen !== id),
                                            )
                                        }
                                    />
                                    {title}
                                </label>
                            );
                        })}
                    </div>
                    <FieldError message={tripError} />
                </Section>
            )}
            <SaveBar label={newsletter ? 'Save changes' : 'Save draft'} processing={form.processing} />
        </form>
    );
}
