import { useForm } from '@inertiajs/react';
import { FeeTable, feeError } from '@/components/fee-table';
import { Field } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Company } from '@/types';

export default function Terms({ company }: { company: Company }) {
    const { data, setData, put, processing, errors, hasErrors, isDirty } = useForm({
        booking_terms: company.booking_terms ?? '',
        cancellation_policy: company.cancellation_policy ?? '',
        waiver: company.waiver ?? '',
        cancellation_fees: company.cancellation_fees,
    });
    const bind = (name: 'booking_terms' | 'cancellation_policy' | 'waiver') => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <PortalLayout isForm title="Terms and cancellation fees" back={{ href: '/settings', label: 'settings' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    put('/settings/terms', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Your words" hint="What guests accept, and what they sign.">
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
                </Section>
                <Section
                    title="Cancellation fees"
                    hint="A share of the price, counted in days before the trip from the day the guest asks. Bookings you already took keep the fees they were sold with."
                >
                    <FeeTable
                        steps={data.cancellation_fees}
                        onChange={(steps) => setData('cancellation_fees', steps)}
                        error={feeError(errors)}
                    />
                </Section>
                <SaveBar
                    label="Save terms"
                    processing={processing}
                    isDirty={isDirty}
                    error={hasErrors ? 'Not saved. Please fix the fields marked in red.' : null}
                />
            </form>
        </PortalLayout>
    );
}
