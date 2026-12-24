import { ConfirmButton } from '@/components/confirm-button';
import { LongForm } from '@/components/form-index';
import { PhotoSection } from '@/components/photo-section';
import { type OfficeRide, RideForm, type RideOptions, rideParts } from '@/components/ride-form';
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
            back={{ href: '/rides', label: 'private vans' }}
            actions={
                <>
                    <ConfirmButton
                        label="Remove"
                        title={`Remove ${title}?`}
                        description="Guests can't book it any more, and it leaves this list. Rides that guests booked already still run. This can't be undone."
                        href={`/rides/${ride.id}`}
                        method="delete"
                    />
                </>
            }
        >
            <LongForm parts={['Photos', ...rideParts]}>
                <PhotoSection photos={photos} addTo={`/packages/${package_id}/photos`} base="/package-photos" />
                <RideForm ride={ride} url={url} vans={vans} countries={countries} time_zones={time_zones} />
            </LongForm>
        </PortalLayout>
    );
}
