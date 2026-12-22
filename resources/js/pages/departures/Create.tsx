import { Link } from '@inertiajs/react';
import { DepartureForm, type PackageChoice } from '@/components/departure-form';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ packages, today }: { packages: PackageChoice[]; today: string }) {
    return (
        <PortalLayout title="New departure">
            {packages.length === 0 ? (
                <div className="grid justify-items-start gap-4">
                    <p className="text-muted-foreground">
                        A departure is one package on one date, so you need a package first.
                    </p>
                    <Button asChild>
                        <Link href="/packages/create">New package</Link>
                    </Button>
                </div>
            ) : (
                <DepartureForm packages={packages} today={today} />
            )}
        </PortalLayout>
    );
}
