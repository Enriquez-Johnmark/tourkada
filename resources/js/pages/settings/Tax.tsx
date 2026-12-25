import { useForm } from '@inertiajs/react';
import { cn } from 'cn';
import { useState } from 'react';
import { CheckChoice, ChoiceList, RadioChoice } from '@/components/choice';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { photoSources, pictureTypes } from '@/lib/pictures';
import type { Photo } from '@/types';

interface Details {
    tax_name: string | null;
    tax_number: string | null;
    tax_address: string | null;
    is_vat_registered: boolean | null;
    gives_receipts: boolean;
    keeps_invoices: boolean;
}

interface Props {
    details: Details;
    certificate: Photo | null;
    /** The first day whose bookings need an invoice, while the company keeps them here. */
    invoices_since: string | null;
}

export default function Tax({ details, certificate, invoices_since }: Props) {
    return (
        <PortalLayout
            isForm
            title="Tax and receipts"
            back={{ href: '/settings', label: 'settings' }}
            actions={
                certificate && (
                    <Button asChild variant="outline">
                        <a href="/registration">See it on your site</a>
                    </Button>
                )
            }
        >
            <p className="max-w-prose">
                Tourkada doesn't make the invoice that you owe your guests. You still write it in your booklet, or in
                the software you registered with the BIR. Tourkada tells you which bookings need one, and keeps its
                number.
            </p>
            <TaxForm details={details} since={invoices_since} />
            <Certificate certificate={certificate} />
        </PortalLayout>
    );
}

function TaxForm({ details, since }: { details: Details; since: string | null }) {
    const form = useForm({
        ...details,
        tax_name: details.tax_name ?? '',
        tax_number: details.tax_number ?? '',
        tax_address: details.tax_address ?? '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/tax', {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: (page) => {
                        // The TIN comes back with its dashes...
                        const { tax_number } = (page.props as unknown as Props).details;
                        const saved = { ...data, tax_number: tax_number ?? '' };
                        form.setDefaults(saved);
                        setData(saved);
                    },
                });
            }}
        >
            <Section title="Your business" hint="As it is on your BIR Certificate of Registration (Form 2303).">
                <Field id="tax_name" label="Registered name" error={errors.tax_name}>
                    <Input
                        id="tax_name"
                        required
                        maxLength={200}
                        aria-invalid={errors.tax_name ? true : undefined}
                        value={data.tax_name}
                        onChange={(event) => setData('tax_name', event.target.value)}
                    />
                </Field>
                <Field
                    id="tax_number"
                    label="TIN"
                    hint="With the branch code at the end, such as 123-456-789-00000."
                    error={errors.tax_number}
                >
                    <Input
                        id="tax_number"
                        className="max-w-64 tabular-nums"
                        required
                        inputMode="numeric"
                        maxLength={30}
                        aria-invalid={errors.tax_number ? true : undefined}
                        value={data.tax_number}
                        onChange={(event) => setData('tax_number', event.target.value)}
                    />
                </Field>
                <Field id="tax_address" label="Registered address" error={errors.tax_address}>
                    <Textarea
                        id="tax_address"
                        rows={2}
                        required
                        maxLength={500}
                        aria-invalid={errors.tax_address ? true : undefined}
                        value={data.tax_address}
                        onChange={(event) => setData('tax_address', event.target.value)}
                    />
                </Field>
                <ChoiceList title="Is your company registered for VAT?" error={errors.is_vat_registered}>
                    <RadioChoice
                        name="is_vat_registered"
                        checked={data.is_vat_registered === true}
                        onSelect={() => setData('is_vat_registered', true)}
                        title="Yes, for VAT"
                    />
                    <RadioChoice
                        name="is_vat_registered"
                        checked={data.is_vat_registered === false}
                        onSelect={() => setData('is_vat_registered', false)}
                        title="No, non-VAT"
                    />
                </ChoiceList>
            </Section>
            <Section title="What Tourkada does with it">
                <div className="grid gap-2">
                    <CheckChoice
                        checked={data.gives_receipts}
                        onChange={(isOn) => setData('gives_receipts', isOn)}
                        title="Give guests a payment receipt"
                    >
                        A page to print, with what they booked and paid. It says that it is not an invoice.
                    </CheckChoice>
                    <CheckChoice
                        checked={data.keeps_invoices}
                        onChange={(isOn) => setData('keeps_invoices', isOn)}
                        title="Keep track of your invoices"
                    >
                        {since
                            ? `You see which bookings still need one, since ${formatDay(since)}.`
                            : 'You see which bookings still need one, from today. Guests can say whose name goes on it.'}
                    </CheckChoice>
                </div>
            </Section>
            <SaveBar
                label="Save tax details"
                processing={form.processing}
                isDirty={form.isDirty}
                error={form.hasErrors ? (errors.status ?? 'Check the marked fields.') : null}
            />
        </form>
    );
}

/** Saved on its own, because a picture is large. */
function Certificate({ certificate }: { certificate: Photo | null }) {
    const form = useForm<{ photo: File | null }>({ photo: null });
    // A file field can only be emptied by drawing it again...
    const [round, setRound] = useState(0);

    return (
        <Section
            title="Your certificate on your site"
            hint="A business that sells online has to show its BIR Certificate of Registration on its site. Add a picture, and your site gets a page with it. It is saved on its own."
        >
            {certificate && (
                <div className="flex flex-wrap items-end gap-4">
                    <img
                        {...photoSources(certificate)}
                        sizes="12rem"
                        alt={certificate.description}
                        className="max-h-64 w-auto max-w-48 rounded-md border bg-muted object-contain"
                    />
                    <ConfirmButton
                        label="Remove certificate"
                        title="Remove the certificate?"
                        description="The page with it goes off your site, and the picture is deleted for good."
                        href="/settings/tax/certificate"
                        method="delete"
                    />
                </div>
            )}
            <form
                className={cn('grid gap-5', certificate && 'border-t pt-5')}
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/settings/tax/certificate', {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => {
                            form.reset();
                            setRound(round + 1);
                        },
                    });
                }}
            >
                <Field
                    id="certificate"
                    label={certificate ? 'Use another picture' : 'Picture of the certificate'}
                    hint="JPEG, PNG or WebP, up to 10 MB. Everyone can see it, so take the certificate and nothing else."
                    error={form.errors.photo}
                >
                    <Input
                        key={round}
                        id="certificate"
                        type="file"
                        required
                        accept={pictureTypes}
                        aria-invalid={form.errors.photo ? true : undefined}
                        onChange={(event) => form.setData('photo', event.target.files?.[0] ?? null)}
                    />
                </Field>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        {form.processing ? 'Saving…' : 'Save certificate'}
                    </Button>
                </div>
            </form>
        </Section>
    );
}
