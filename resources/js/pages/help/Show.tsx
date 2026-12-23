import { Link } from '@inertiajs/react';
import { PostText } from '@/components/post-text';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { HelpTopic } from '@/types';

export default function Show({ topic, text }: { topic: HelpTopic; text: string }) {
    return (
        <PortalLayout
            title={topic.title}
            actions={
                <Button variant="outline" asChild>
                    <Link href="/help">All help</Link>
                </Button>
            }
        >
            <div className="max-w-prose">
                <PostText text={text} />
            </div>
        </PortalLayout>
    );
}
