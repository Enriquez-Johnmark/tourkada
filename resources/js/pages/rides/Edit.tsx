import { Link } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { PhotoSection } from '@/components/photo-section';
import { type OfficeRide, RideForm, type RideOptions } from '@/components/ride-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { PackagePhoto } from '@/types';

interface Props extends RideOptions {
    ride: OfficeRide;
    title: string;
    package_id: number;
    photos: PackagePhoto[];
    url: string | null;
}

export default function Edit({ ride, title, package_id, photos, url, vans, countries, time_zones }: Props) {
    return (
        <PortalLayout
            title={title}
            actions={
                <>
                    <ConfirmButton
                        label="Remove"
                        title={`Remove ${title}?`}
                        description="Guests can't book it any more, and it leaves this list. Rides that guests booked already still run. This can't be undone."
                        href={`/rides/${ride.id}`}
                        method="delete"
                    />
                    <Button variant="outline" asChild>
                        <Link href="/rides">Back to private vans</Link>
                    </Button>
                </>
            }
        >
            <RideForm ride={ride} url={url} vans={vans} countries={countries} time_zones={time_zones} />
            <PhotoSection photos={photos} addTo={`/packages/${package_id}/photos`} base="/package-photos" />
        </PortalLayout>
    );
}
