import { Link, useForm } from '@inertiajs/react';
import { Section } from '@/components/form-section';
import { PaymentWayFields, type WayData } from '@/components/payment-way-fields';
import { Button } from '@/components/ui/button';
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
        <PortalLayout
            title={way.name}
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings/payments">Back</Link>
                </Button>
            }
        >
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(`/settings/payments/ways/${way.id}`, { onError: focusFirstError });
                }}
            >
                <Section title="What guests see">
                    <PaymentWayFields form={form} saved={way} />
                    <Button type="submit" className="w-fit" disabled={form.processing}>
                        Save
                    </Button>
                </Section>
            </form>
        </PortalLayout>
    );
}
