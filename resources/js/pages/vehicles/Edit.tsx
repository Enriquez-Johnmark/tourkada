import { useForm } from '@inertiajs/react';
import { SaveBar, Section } from '@/components/form-section';
import { type VehicleData, VehicleFields } from '@/components/vehicle-fields';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Vehicle } from '@/types';

export default function Edit({ vehicle }: { vehicle: Vehicle }) {
    const form = useForm<VehicleData>({
        name: vehicle.name,
        kind: vehicle.kind,
        seats: String(vehicle.seats),
    });

    return (
        <PortalLayout isForm title={vehicle.name} back={{ href: '/vehicles', label: 'vans and boats' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/vehicles/${vehicle.id}`, { onError: focusFirstError });
                }}
            >
                <Section title="Details">
                    <VehicleFields
                        data={form.data}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                        errors={form.errors}
                    />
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
