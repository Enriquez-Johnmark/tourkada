import { LongForm } from '@/components/form-index';
import { RideForm, type RideOptions, rideParts } from '@/components/ride-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create(options: RideOptions) {
    return (
        <PortalLayout title="New ride" back={{ href: '/rides', label: 'private vans' }}>
            <LongForm parts={rideParts}>
                <RideForm vans={options.vans} countries={options.countries} time_zones={options.time_zones} />
            </LongForm>
        </PortalLayout>
    );
}
