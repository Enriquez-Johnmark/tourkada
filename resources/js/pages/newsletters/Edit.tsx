import { Link, usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { FieldError } from '@/components/field';
import { NewsletterForm } from '@/components/newsletter-form';
import { Notice } from '@/components/notice';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, plural } from '@/lib/format';
import type { Newsletter, SharedProps } from '@/types';

interface Props {
    newsletter: Newsletter;
    packages: { id: number; title: string }[];
    subscribers: number;
    is_on: boolean;
    my_email: string;
}

export default function Edit({ newsletter, packages, subscribers, is_on, my_email }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const { id, subject, body, package_ids, sent_at, sent_by, recipients, updated_at } = newsletter;
    const path = `/newsletters/${id}`;

    if (sent_at) {
        const shown = packages.filter((tour) => package_ids.includes(tour.id));

        return (
            <PortalLayout isForm title={subject} back={{ href: '/newsletters', label: 'news' }}>
                <p className="text-muted-foreground">
                    Sent by {sent_by} to {plural(recipients ?? 0, 'person', 'people')}, {formatDateTime(sent_at)}
                </p>
                <p className="max-w-prose break-words whitespace-pre-wrap">{body}</p>
                {shown.length > 0 && (
                    <p className="text-sm text-muted-foreground">
                        It showed {shown.map((tour) => tour.title).join(', ')}.
                    </p>
                )}
            </PortalLayout>
        );
    }

    return (
        <PortalLayout
            isForm
            title={subject}
            back={{ href: '/newsletters', label: 'news' }}
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={`${path}/test`} method="post" as="button" preserveScroll>
                            Send me a test
                        </Link>
                    </Button>
                    {is_on && subscribers > 0 && (
                        <ConfirmButton
                            label="Send"
                            title={`Send this to ${plural(subscribers, 'person', 'people')}?`}
                            description="It goes out now and can't be taken back. Save any changes on this page first."
                            href={`${path}/sending`}
                            variant="default"
                        />
                    )}
                    <ConfirmButton
                        label="Delete"
                        title="Delete this draft?"
                        description="Its text is gone for good."
                        href={path}
                        method="delete"
                    />
                </>
            }
        >
            <p className="text-muted-foreground">A draft. A test goes only to {my_email}, as it was last saved.</p>
            <FieldError message={errors.status} />
            {subscribers === 0 && <Notice>Nobody gets your news yet, so there is nobody to send this to.</Notice>}
            <NewsletterForm key={updated_at} newsletter={newsletter} packages={packages} />
        </PortalLayout>
    );
}
