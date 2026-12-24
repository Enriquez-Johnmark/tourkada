import { Link } from '@inertiajs/react';
import { DepartureForm, type Wish } from '@/components/departure-form';
import { Button } from '@/components/ui/button';
import type { PackageChoice } from '@/components/package-select';
import { PortalLayout } from '@/layouts/portal-layout';

interface Props {
    packages: PackageChoice[];
    today: string;
    /** What someone asked for in Messages. */
    wish: Wish | null;
}

export default function Create({ packages, today, wish }: Props) {
    return (
        <PortalLayout
            isForm
            title={wish ? 'New private trip' : 'New departure'}
            back={{ href: '/departures', label: 'departures' }}
        >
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
                <DepartureForm packages={packages} today={today} wish={wish ?? undefined} />
            )}
        </PortalLayout>
    );
}
