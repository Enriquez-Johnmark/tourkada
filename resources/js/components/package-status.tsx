import { Badge } from '@/components/ui/badge';
import type { PackageStatus } from '@/types';

export function PackageStatusBadge({ status }: { status: PackageStatus }) {
    switch (status) {
        case 'published':
            return <Badge>Published</Badge>;
        case 'archived':
            return <Badge variant="outline">Archived</Badge>;
        case 'draft':
            return <Badge variant="secondary">Draft</Badge>;
    }
}
