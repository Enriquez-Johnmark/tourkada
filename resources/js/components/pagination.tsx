import { Link } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import type { Paginated } from '@/types';

export function Pagination({ page }: { page: Paginated<unknown> }) {
    if (page.last_page <= 1) {
        return null;
    }

    return (
        <nav aria-label="Pages" className="flex items-center justify-between gap-4 text-sm">
            <span className="text-muted-foreground">
                Page {page.current_page} of {page.last_page}
            </span>
            <div className="flex gap-2">
                <PageLink url={page.prev_page_url} label="Previous" />
                <PageLink url={page.next_page_url} label="Next" />
            </div>
        </nav>
    );
}

function PageLink({ url, label }: { url: string | null; label: string }) {
    return url ? (
        <Button asChild variant="outline" size="sm">
            <Link href={url}>{label}</Link>
        </Button>
    ) : (
        <Button variant="outline" size="sm" disabled>
            {label}
        </Button>
    );
}
