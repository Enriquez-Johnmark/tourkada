import { Badge } from '@/components/ui/badge';
import { formatDateTime } from '@/lib/format';

export function PostStatusBadge({ publishedAt }: { publishedAt: string | null }) {
    if (!publishedAt) {
        return <Badge variant="secondary">Draft</Badge>;
    }

    return new Date(publishedAt) > new Date() ? (
        <Badge variant="outline">Appears {formatDateTime(publishedAt)}</Badge>
    ) : (
        <Badge>Published</Badge>
    );
}
