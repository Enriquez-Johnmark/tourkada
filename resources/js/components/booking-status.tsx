import { Badge } from '@/components/ui/badge';
import type { SeatState } from '@/types';

export function BookingStatusBadge({ state }: { state: SeatState }) {
    switch (state) {
        case 'held':
            return <Badge variant="outline">Held</Badge>;
        case 'confirmed':
            return <Badge>Confirmed</Badge>;
        case 'expired':
            return <Badge variant="secondary">Expired</Badge>;
        case 'cancelled':
            return (
                <Badge variant="outline" className="border-destructive/50 text-destructive">
                    Cancelled
                </Badge>
            );
    }
}
