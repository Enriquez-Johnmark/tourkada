import { LongForm } from '@/components/form-index';
import { type Labels, PackageForm, packageParts } from '@/components/package-form';
import { PortalLayout } from '@/layouts/portal-layout';
import type { FeeStep } from '@/types';

interface Props {
    company_fees: FeeStep[];
    countries: string[];
    time_zones: Record<string, string[]>;
    labels: Labels;
}

export default function Create({ company_fees, countries, time_zones, labels }: Props) {
    return (
        <PortalLayout title="New package" back={{ href: '/packages', label: 'packages' }}>
            <LongForm parts={packageParts}>
                <PackageForm labels={labels} countries={countries} timeZones={time_zones} companyFees={company_fees} />
            </LongForm>
        </PortalLayout>
    );
}
