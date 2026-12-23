import { NewsletterForm } from '@/components/newsletter-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ packages }: { packages: { id: number; title: string }[] }) {
    return (
        <PortalLayout title="Write news">
            <NewsletterForm packages={packages} />
        </PortalLayout>
    );
}
