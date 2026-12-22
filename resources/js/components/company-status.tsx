import { Badge } from '@/components/ui/badge';
import type { CompanyStatus } from '@/types';

export function CompanyStatusBadge({ status }: { status: CompanyStatus }) {
    switch (status) {
        case 'active':
            return <Badge variant="secondary">Active</Badge>;
        case 'suspended':
            return <Badge variant="destructive">Suspended</Badge>;
        case 'closed':
            return <Badge variant="outline">Closed</Badge>;
    }
}
