import { Link, useForm } from '@inertiajs/react';
import { FeeTable, feeError } from '@/components/fee-table';
import { Field } from '@/components/field';
import { SaveBar } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Company } from '@/types';

export default function Terms({ company }: { company: Company }) {
    const { data, setData, put, processing, errors, hasErrors } = useForm({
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
        <PortalLayout
            title="Terms and cancellation fees"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    put('/settings/terms', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <div className="grid max-w-3xl gap-5">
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
                </div>
                <SaveBar
                    label="Save terms"
                    processing={processing}
                    error={hasErrors ? 'Not saved. Please fix the fields marked in red.' : null}
                />
            </form>
        </PortalLayout>
    );
}
