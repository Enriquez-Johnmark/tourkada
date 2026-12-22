import { PostForm } from '@/components/post-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ categories }: { categories: string[] }) {
    return (
        <PortalLayout title="New post">
            <PostForm categories={categories} />
        </PortalLayout>
    );
}
