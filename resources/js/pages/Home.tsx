import { PortalLayout } from '@/layouts/portal-layout';

export default function Home() {
    return (
        <PortalLayout title="Your departures">
            <p className="text-muted-foreground">
                You have no departures yet. The trips you're assigned to will be listed here.
            </p>
        </PortalLayout>
    );
}
