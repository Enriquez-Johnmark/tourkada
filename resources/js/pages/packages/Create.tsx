import { type Labels, PackageForm } from '@/components/package-form';
import { PortalLayout } from '@/layouts/portal-layout';
import type { FeeStep } from '@/types';

interface Props {
    company_fees: FeeStep[];
    countries: string[];
    labels: Labels;
}

export default function Create({ company_fees, countries, labels }: Props) {
    return (
        <PortalLayout title="New package">
            <PackageForm labels={labels} countries={countries} companyFees={company_fees} />
        </PortalLayout>
    );
}
