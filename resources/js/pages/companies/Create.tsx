import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError, toSlug } from '@/lib/forms';

export default function Create({ domain }: { domain: string }) {
    const { data, setData, post, processing, errors, hasErrors, isDirty } = useForm({
        name: '',
        slug: '',
        admin_name: '',
        admin_email: '',
    });
    const [slugFollowsName, setSlugFollowsName] = useState(true);

    return (
        <PortalLayout isForm title="Add a company" back={{ href: '/companies', label: 'companies' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    post('/companies', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Company">
                    <Field id="name" label="Company name" error={errors.name}>
                        <Input
                            id="name"
                            required
                            maxLength={150}
                            aria-invalid={errors.name ? true : undefined}
                            value={data.name}
                            onChange={(event) => {
                                const name = event.target.value;
                                setData({
                                    ...data,
                                    name,
                                    slug: slugFollowsName ? toSlug(name).slice(0, 40) : data.slug,
                                });
                            }}
                        />
                    </Field>
                    <Field
                        id="slug"
                        label="Web address"
                        hint="Small letters, numbers and dashes. This can't be changed later."
                        error={errors.slug}
                    >
                        <div className="flex items-center gap-2">
                            <Input
                                id="slug"
                                required
                                minLength={3}
                                maxLength={40}
                                className="max-w-60"
                                autoCapitalize="none"
                                spellCheck={false}
                                aria-invalid={errors.slug ? true : undefined}
                                value={data.slug}
                                onChange={(event) => {
                                    setSlugFollowsName(false);
                                    setData('slug', event.target.value);
                                }}
                            />
                            <span className="min-w-0 text-sm break-all text-muted-foreground">.{domain}</span>
                        </div>
                    </Field>
                </Section>
                <Section title="First Admin">
                    <p className="max-w-prose text-sm text-muted-foreground">
                        They'll get an email with a link to choose a password. It works for 72 hours. After that, they
                        can invite the rest of their team.
                    </p>
                    <Pair>
                        <Field id="admin_name" label="Name" error={errors.admin_name}>
                            <Input
                                id="admin_name"
                                required
                                aria-invalid={errors.admin_name ? true : undefined}
                                value={data.admin_name}
                                onChange={(event) => setData('admin_name', event.target.value)}
                            />
                        </Field>
                        <Field id="admin_email" label="Email" error={errors.admin_email}>
                            <Input
                                id="admin_email"
                                type="email"
                                required
                                aria-invalid={errors.admin_email ? true : undefined}
                                value={data.admin_email}
                                onChange={(event) => setData('admin_email', event.target.value)}
                            />
                        </Field>
                    </Pair>
                </Section>
                <SaveBar
                    label="Add company and send invitation"
                    processing={processing}
                    isDirty={isDirty}
                    error={hasErrors ? 'Not added. Please fix the fields marked in red.' : null}
                />
            </form>
        </PortalLayout>
    );
}
