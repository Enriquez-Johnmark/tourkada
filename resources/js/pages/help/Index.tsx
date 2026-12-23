import { Link, usePage } from '@inertiajs/react';
import { PortalLayout } from '@/layouts/portal-layout';
import type { HelpTopic, SharedProps } from '@/types';

export default function Index({ topics }: { topics: HelpTopic[] }) {
    const { is_platform } = usePage<SharedProps>().props.site;

    return (
        <PortalLayout title="Help">
            <p className="max-w-prose">Each page has a Help button too, which opens what is written about that page.</p>
            <ul className="divide-y rounded-lg border bg-card">
                {topics.map(({ slug, title }) => (
                    <li key={slug}>
                        <Link
                            href={`/help/${slug}`}
                            className="flex min-h-11 items-center px-4 py-3 font-medium hover:bg-accent"
                        >
                            {title}
                        </Link>
                    </li>
                ))}
            </ul>
            {!is_platform && (
                <p className="max-w-prose text-sm text-muted-foreground">
                    Is something not here? Ask an Admin at your company.
                </p>
            )}
        </PortalLayout>
    );
}
