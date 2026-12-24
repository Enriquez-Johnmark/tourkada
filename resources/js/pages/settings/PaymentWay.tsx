import { useForm } from '@inertiajs/react';
import { SaveBar, Section } from '@/components/form-section';
import { PaymentWayFields, type WayData } from '@/components/payment-way-fields';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { PaymentWay as Way } from '@/types';

export default function PaymentWay({ way }: { way: Way }) {
    const form = useForm<WayData>({
        name: way.name,
        account_name: way.account_name ?? '',
        account_number: way.account_number ?? '',
        instructions: way.instructions ?? '',
        code: null,
        removes_code: false,
    });

    return (
        <PortalLayout isForm title={way.name} back={{ href: '/settings/payments', label: 'how guests pay' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(`/settings/payments/ways/${way.id}`, { onError: focusFirstError });
                }}
            >
                <Section title="What guests see">
                    <PaymentWayFields form={form} saved={way} />
                </Section>
                <SaveBar
                    label="Save"
                    processing={form.processing}
                    isDirty={form.isDirty}
                    error={form.hasErrors ? 'Check the marked fields.' : null}
                />
            </form>
        </PortalLayout>
    );
}
