import { Badge } from '@/components/ui/badge';
import type { DepartureStatus } from '@/types';

export function DepartureStatusBadge({ status }: { status: DepartureStatus }) {
    switch (status) {
        case 'draft':
            return <Badge variant="secondary">Draft</Badge>;
        case 'scheduled':
            return <Badge variant="outline">Scheduled</Badge>;
        case 'confirmed':
            return <Badge>Confirmed</Badge>;
        case 'completed':
            return <Badge variant="secondary">Completed</Badge>;
        case 'cancelled':
            return (
                <Badge variant="outline" className="border-destructive/50 text-destructive">
                    Cancelled
                </Badge>
            );
        case 'moved':
            return <Badge variant="outline">Moved</Badge>;
    }
}
