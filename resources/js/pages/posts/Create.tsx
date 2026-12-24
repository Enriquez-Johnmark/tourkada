import { PostForm } from '@/components/post-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ categories }: { categories: string[] }) {
    return (
        <PortalLayout isForm title="New post" back={{ href: '/posts', label: 'blog' }}>
            <PostForm categories={categories} />
        </PortalLayout>
    );
}
