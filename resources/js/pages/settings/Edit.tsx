import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { FeeTable, feeError } from '@/components/fee-table';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { pictureTypes } from '@/lib/pictures';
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
        waiver: company.waiver ?? '',
        cancellation_fees: company.cancellation_fees,
        takes_online_bookings: company.takes_online_bookings,
        asks_for_reviews: company.asks_for_reviews,
        takes_private_trips: company.takes_private_trips,
        sends_news: company.sends_news,
        guest_details_months: company.guest_details_months,
    });

    const bind = (
        name: Exclude<
            keyof typeof data,
            | 'cancellation_fees'
            | 'takes_online_bookings'
            | 'asks_for_reviews'
            | 'takes_private_trips'
            | 'sends_news'
            | 'guest_details_months'
        >,
    ) => ({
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
                        <Link href="/settings/site">Pages of your site</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings/support">Support access</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings/guest-details">A guest's details</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings/import">Bring your data along</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings/export">Download your data</Link>
                    </Button>
                </>
            }
        >
            <LogoForm logo={company.logo} />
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
                    <Field
                        id="waiver"
                        label="Waiver"
                        hint="Guests sign these words before a trip whose package asks for it. Let a lawyer read them first."
                        error={errors.waiver}
                    >
                        <Textarea {...bind('waiver')} rows={6} maxLength={20000} />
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
                <Section title="Booking site">
                    <p className="max-w-prose text-sm text-muted-foreground">
                        Your published packages and their dates are on{' '}
                        <a href={url} className="break-all text-foreground underline">
                            {url}
                        </a>
                        . Customers can't pay there. A booking holds its seats for 24 hours, and you confirm it.
                    </p>
                    <label className="flex min-h-11 items-center gap-3 text-sm">
                        <Checkbox
                            checked={data.takes_online_bookings}
                            onCheckedChange={(checked) => setData('takes_online_bookings', checked === true)}
                        />
                        Let customers book on the site
                    </label>
                    <div>
                        <label className="flex min-h-11 items-center gap-3 text-sm">
                            <Checkbox
                                checked={data.asks_for_reviews}
                                onCheckedChange={(checked) => setData('asks_for_reviews', checked === true)}
                            />
                            Ask guests for a review after their trip
                        </label>
                        <p className="max-w-prose text-xs text-muted-foreground">
                            One email per booking, the day after the trip. Reviews appear on your site at once, good or
                            bad, and you can reply to them.
                        </p>
                    </div>
                    <div>
                        <label className="flex min-h-11 items-center gap-3 text-sm">
                            <Checkbox
                                checked={data.takes_private_trips}
                                onCheckedChange={(checked) => setData('takes_private_trips', checked === true)}
                            />
                            Let groups ask for a private trip
                        </label>
                        <p className="max-w-prose text-xs text-muted-foreground">
                            Adds a page with a form to your site. Requests arrive in Messages, and you decide about each
                            one.
                        </p>
                    </div>
                    <div>
                        <label className="flex min-h-11 items-center gap-3 text-sm">
                            <Checkbox
                                checked={data.sends_news}
                                onCheckedChange={(checked) => setData('sends_news', checked === true)}
                            />
                            Send news by email
                        </label>
                        <p className="max-w-prose text-xs text-muted-foreground">
                            People can ask for it on your site and when they book. Only those who say yes from their own
                            inbox get it, and each email has a link that stops it.
                        </p>
                    </div>
                </Section>
                <Section title="Guests' details">
                    <Field
                        id="guest_details_months"
                        label="Delete details after"
                        hint="Names, birthdays, contact details and messages are deleted this long after the trip, and can't be brought back. Prices, dates and nationalities stay for your reports."
                        error={errors.guest_details_months}
                    >
                        <Select
                            value={String(data.guest_details_months ?? 'never')}
                            onValueChange={(value) =>
                                setData('guest_details_months', value === 'never' ? null : Number(value))
                            }
                        >
                            <SelectTrigger
                                id="guest_details_months"
                                className="w-full sm:max-w-xs"
                                aria-invalid={errors.guest_details_months ? true : undefined}
                            >
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="never">Keep until someone deletes them</SelectItem>
                                {[1, 2, 3, 5, 10].map((years) => (
                                    <SelectItem key={years} value={String(years * 12)}>
                                        {plural(years, 'year')}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </Field>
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
