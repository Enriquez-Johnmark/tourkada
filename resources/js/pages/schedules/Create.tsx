import { Link } from '@inertiajs/react';
import type { PackageChoice } from '@/components/package-select';
import { ScheduleForm } from '@/components/schedule-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ packages, today }: { packages: PackageChoice[]; today: string }) {
    const published = packages.filter((tour) => tour.status === 'published');

    return (
        <PortalLayout isForm title="New schedule" back={{ href: '/schedules', label: 'schedules' }}>
            {published.length === 0 ? (
                <div className="grid justify-items-start gap-4">
                    <p className="text-muted-foreground">
                        A schedule puts a published package on many dates at once. Publish a package first.
                    </p>
                    <Button asChild>
                        <Link href="/packages">See your packages</Link>
                    </Button>
                </div>
            ) : (
                <>
                    <p className="max-w-prose text-muted-foreground">
                        This creates a scheduled departure on each day you choose, except on your{' '}
                        <Link href="/blackout-dates" className="text-foreground underline underline-offset-4">
                            blackout dates
                        </Link>
                        .
                    </p>
                    <ScheduleForm packages={published} today={today} />
                </>
            )}
        </PortalLayout>
    );
}
