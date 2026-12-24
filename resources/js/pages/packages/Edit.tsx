import { usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { FieldError } from '@/components/field';
import { LongForm } from '@/components/form-index';
import { type Labels, PackageForm, packageParts } from '@/components/package-form';
import { PhotoSection } from '@/components/photo-section';
import { PackageStatusBadge } from '@/components/package-status';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';
import type { FeeStep, PackagePhoto, SharedProps, TourPackage } from '@/types';

interface Props {
    package: TourPackage;
    missing: string[];
    countries: string[];
    time_zones: Record<string, string[]>;
    labels: Labels;
    company_fees: FeeStep[];
    photos: PackagePhoto[];
    /** Bookings with a seat on a coming departure. */
    affected_bookings: number;
    /** People who want to hear when it has a date. */
    waiting_for_dates: number;
}

export default function Edit({
    package: tour,
    missing,
    company_fees,
    countries,
    time_zones,
    labels,
    photos,
    affected_bookings,
    waiting_for_dates,
}: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/packages/${tour.id}`;

    return (
        <PortalLayout
            title={tour.title}
            back={{ href: '/packages', label: 'packages' }}
            badges={<PackageStatusBadge status={tour.status} />}
            actions={
                <>
                    {tour.status === 'draft' && missing.length === 0 && (
                        <ConfirmButton
                            label="Publish"
                            title={`Publish ${tour.title}?`}
                            description="It will be marked ready for customers. Save any changes on this page first."
                            href={`${path}/publication`}
                            variant="default"
                        />
                    )}
                    {tour.status === 'published' && (
                        <ConfirmButton
                            label="Unpublish"
                            title={`Move ${tour.title} back to draft?`}
                            description="Customers won't be able to see it until you publish it again."
                            href={`${path}/publication`}
                            method="delete"
                        />
                    )}
                    <ConfirmButton
                        label="Copy"
                        title={`Copy ${tour.title}?`}
                        description="You get a draft with the same details and photos. This package stays as it is."
                        href={`${path}/copies`}
                    />
                    {tour.status === 'archived' ? (
                        <ConfirmButton
                            label="Restore"
                            title={`Restore ${tour.title}?`}
                            description="It comes back as a draft, so you can check it before publishing."
                            href={`${path}/archive`}
                            method="delete"
                        />
                    ) : (
                        <ConfirmButton
                            label="Archive"
                            title={`Archive ${tour.title}?`}
                            description="It leaves the package list and can't be sold. You can restore it later."
                            href={`${path}/archive`}
                        />
                    )}
                </>
            }
        >
            <FieldError message={errors.status} />
            {tour.status === 'draft' && missing.length > 0 && (
                <p className="rounded-md border bg-card px-3 py-2 text-sm">
                    Before you can publish, add {missing.join(', ')}.
                </p>
            )}
            {waiting_for_dates > 0 && (
                <p className="rounded-md border bg-card px-3 py-2 text-sm">
                    {plural(waiting_for_dates, 'person wants', 'people want')} to hear when this trip has a date. We
                    write to them within minutes after you schedule one.
                </p>
            )}
            <LongForm parts={['Photos', ...packageParts]}>
                <PhotoSection photos={photos} addTo={`/packages/${tour.id}/photos`} base="/package-photos" />
                <PackageForm
                    key={tour.id}
                    tour={tour}
                    labels={labels}
                    countries={countries}
                    timeZones={time_zones}
                    companyFees={company_fees}
                    affectedBookings={affected_bookings}
                />
            </LongForm>
        </PortalLayout>
    );
}
