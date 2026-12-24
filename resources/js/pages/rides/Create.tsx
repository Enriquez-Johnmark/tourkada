import { Link } from '@inertiajs/react';
import { RideForm, type RideOptions } from '@/components/ride-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create(options: RideOptions) {
    return (
        <PortalLayout
            title="New ride"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/rides">Back to private vans</Link>
                </Button>
            }
        >
            <RideForm vans={options.vans} countries={options.countries} time_zones={options.time_zones} />
        </PortalLayout>
    );
}
