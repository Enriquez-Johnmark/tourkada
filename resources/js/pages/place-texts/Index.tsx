import { Link } from '@inertiajs/react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { PlaceText } from '@/types';

export default function Index({ places }: { places: PlaceText[] }) {
    return (
        <PortalLayout
            title="Texts about places"
            actions={
                <Button asChild variant="outline">
                    <Link href="/settings/site">Back to pages</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                Every place you go to has its own page on your site. Say in a few sentences what travellers find there,
                and why you like to take them.
            </p>
            {places.length === 0 ? (
                <p className="max-w-prose text-muted-foreground">
                    No package names a place yet. Write one under Place in{' '}
                    <Link href="/packages" className="underline underline-offset-4">
                        your packages
                    </Link>
                    , such as Bohol.
                </p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {places.map(({ name, slug, body, has_page }) => (
                        <li
                            key={slug}
                            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3"
                        >
                            <div className="grid min-w-0 flex-1 basis-60 gap-1">
                                <h2 className="flex flex-wrap items-center gap-2 font-medium break-words">
                                    {name}
                                    {!has_page && <Badge variant="secondary">Not on your site</Badge>}
                                </h2>
                                <p className="line-clamp-2 text-sm text-muted-foreground">{body ?? 'No text yet'}</p>
                            </div>
                            <Button variant="outline" asChild>
                                <Link href={`/settings/site/places/${slug}/edit`}>
                                    {body ? 'Edit' : 'Write'}
                                    <span className="sr-only"> the text about {name}</span>
                                </Link>
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </PortalLayout>
    );
}
