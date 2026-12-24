import { NewsletterForm } from '@/components/newsletter-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ packages }: { packages: { id: number; title: string }[] }) {
    return (
        <PortalLayout isForm title="Write news" back={{ href: '/newsletters', label: 'news' }}>
            <NewsletterForm packages={packages} />
        </PortalLayout>
    );
}
