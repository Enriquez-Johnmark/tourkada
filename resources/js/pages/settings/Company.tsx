import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { pictureTypes } from '@/lib/pictures';
import type { Company as CompanyDetails } from '@/types';

export default function Company({ company, url }: { company: CompanyDetails; url: string }) {
    const { data, setData, put, processing, errors, hasErrors } = useForm({
        name: company.name,
        contact_email: company.contact_email ?? '',
        contact_phone: company.contact_phone ?? '',
        address: company.address ?? '',
        dot_accreditation: company.dot_accreditation ?? '',
        email_sender_name: company.email_sender_name ?? '',
    });
    const bind = (name: keyof typeof data) => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <PortalLayout
            title="Company details"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <LogoForm logo={company.logo} />
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    put('/settings/company', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Details">
                    <Field id="name" label="Company name" error={errors.name}>
                        <Input {...bind('name')} required maxLength={150} />
                    </Field>
                    <p className="text-sm text-muted-foreground">
                        Your web address is <span className="break-all text-foreground">{url}</span>
                    </p>
                    <Pair>
                        <Field id="contact_email" label="Email for customers" error={errors.contact_email}>
                            <Input {...bind('contact_email')} type="email" />
                        </Field>
                        <Field id="contact_phone" label="Phone for customers" error={errors.contact_phone}>
                            <Input {...bind('contact_phone')} type="tel" maxLength={50} />
                        </Field>
                    </Pair>
                    <Field id="address" label="Office address" error={errors.address}>
                        <Textarea {...bind('address')} rows={2} maxLength={500} />
                    </Field>
                    <Field
                        id="dot_accreditation"
                        label="DOT accreditation number"
                        hint="From the Department of Tourism. It will appear at the bottom of your booking site."
                        error={errors.dot_accreditation}
                    >
                        <Input {...bind('dot_accreditation')} maxLength={100} />
                    </Field>
                    <Field
                        id="email_sender_name"
                        label="Sender name on emails"
                        hint="Leave blank to use the company name."
                        error={errors.email_sender_name}
                    >
                        <Input {...bind('email_sender_name')} maxLength={100} />
                    </Field>
                </Section>
                <SaveBar
                    label="Save details"
                    processing={processing}
                    error={hasErrors ? 'Not saved. Please fix the fields marked in red.' : null}
                />
            </form>
        </PortalLayout>
    );
}

/** Saved on its own, because a picture is sent as soon as it's chosen. */
function LogoForm({ logo }: { logo: string | null }) {
    const form = useForm<{ logo: File | null }>({ logo: null });

    return (
        <Section title="Logo">
            {logo && (
                <div className="flex flex-wrap items-center gap-4">
                    <img
                        src={`/pictures/${logo}`}
                        alt="Your logo"
                        className="h-16 w-auto max-w-full rounded-md border bg-white object-contain p-2"
                    />
                    <ConfirmButton
                        label="Remove"
                        title="Remove your logo?"
                        description="Your company name takes its place."
                        href="/settings/logo"
                        method="delete"
                    />
                </div>
            )}
            <Field
                id="logo"
                label={logo ? 'Replace it' : 'Add your logo'}
                hint="A PNG, JPEG or WebP picture of up to 5 MB. It appears here, on your emails and on your booking site."
                error={form.errors.logo}
            >
                <Input
                    id="logo"
                    type="file"
                    accept={pictureTypes}
                    disabled={form.processing}
                    aria-invalid={form.errors.logo ? true : undefined}
                    className="max-w-sm"
                    onChange={(event) => {
                        const file = event.target.files?.[0];
                        event.target.value = '';

                        if (file) {
                            form.transform(() => ({ logo: file }));
                            form.post('/settings/logo', { preserveScroll: true });
                        }
                    }}
                />
            </Field>
        </Section>
    );
}
