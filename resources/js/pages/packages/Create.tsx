import { PackageForm } from '@/components/package-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create() {
    return (
        <PortalLayout title="New package">
            <PackageForm />
        </PortalLayout>
    );
}
