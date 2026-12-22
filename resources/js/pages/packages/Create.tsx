import { PackageForm } from '@/components/package-form';
import { PortalLayout } from '@/layouts/portal-layout';
import type { FeeStep } from '@/types';

export default function Create({ company_fees }: { company_fees: FeeStep[] }) {
    return (
        <PortalLayout title="New package">
            <PackageForm companyFees={company_fees} />
        </PortalLayout>
    );
}
