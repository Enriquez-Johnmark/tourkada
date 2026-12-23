import { type Labels, PackageForm } from '@/components/package-form';
import { PortalLayout } from '@/layouts/portal-layout';
import type { FeeStep } from '@/types';

export default function Create({ company_fees, labels }: { company_fees: FeeStep[]; labels: Labels }) {
    return (
        <PortalLayout title="New package">
            <PackageForm labels={labels} companyFees={company_fees} />
        </PortalLayout>
    );
}
