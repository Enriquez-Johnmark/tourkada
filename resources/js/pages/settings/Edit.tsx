import { Link, useForm } from '@inertiajs/react';
import { FeeTable, feeError } from '@/components/fee-table';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Company } from '@/types';

const defaultColor = '#0f5c63';

export default function Edit({ company, url }: { company: Company; url: string }) {
    const { data, setData, put, processing, errors, hasErrors } = useForm({
        name: company.name,
        contact_email: company.contact_email ?? '',
        contact_phone: company.contact_phone ?? '',
        address: company.address ?? '',
        dot_accreditation: company.dot_accreditation ?? '',
        brand_color: company.brand_color ?? '',
        email_sender_name: company.email_sender_name ?? '',
        booking_terms: company.booking_terms ?? '',
        cancellation_policy: company.cancellation_policy ?? '',
        cancellation_fees: company.cancellation_fees,
    });

    const bind = (name: Exclude<keyof typeof data, 'cancellation_fees'>) => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <PortalLayout
            title="Settings"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href="/settings/support">Support access</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings/export">Download your data</Link>
                    </Button>
                </>
            }
        >
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    put('/settings', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Company">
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
                </Section>

                <Section title="Brand">
                    <Field
                        id="brand_color"
                        label="Brand color"
                        hint="Used for buttons and links. Choose a dark color so white text is easy to read on it."
                        error={errors.brand_color}
                    >
                        <div className="flex items-center gap-2">
                            <input
                                type="color"
                                aria-label="Pick a brand color"
                                className="size-9 shrink-0 cursor-pointer rounded-md border border-input bg-card p-1"
                                value={/^#[0-9a-f]{6}$/i.test(data.brand_color) ? data.brand_color : defaultColor}
                                onChange={(event) => setData('brand_color', event.target.value)}
                            />
                            <Input
                                {...bind('brand_color')}
                                className="max-w-32"
                                placeholder={defaultColor}
                                maxLength={7}
                                spellCheck={false}
                            />
                        </div>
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

                <Section title="Policies">
                    <Field
                        id="booking_terms"
                        label="Booking terms"
                        hint="Customers will have to accept these before they book."
                        error={errors.booking_terms}
                    >
                        <Textarea {...bind('booking_terms')} rows={6} maxLength={20000} />
                    </Field>
                    <Field
                        id="cancellation_policy"
                        label="Cancellation policy"
                        hint="Explain when customers can cancel and what they get back."
                        error={errors.cancellation_policy}
                    >
                        <Textarea {...bind('cancellation_policy')} rows={6} maxLength={20000} />
                    </Field>
                    <FeeTable
                        steps={data.cancellation_fees}
                        onChange={(steps) => setData('cancellation_fees', steps)}
                        error={feeError(errors)}
                    />
                    <p className="text-sm text-muted-foreground">
                        Bookings you already took keep the fees they were sold with.
                    </p>
                </Section>
                <SaveBar
                    label="Save settings"
                    processing={processing}
                    error={hasErrors ? 'Not saved. Please fix the fields marked in red.' : null}
                />
            </form>
        </PortalLayout>
    );
}
