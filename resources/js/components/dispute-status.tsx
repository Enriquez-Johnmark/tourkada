import { Badge } from '@/components/ui/badge';
import type { PaymentDispute } from '@/types';

const statuses = {
    needs_answer: { text: 'Needs your answer', variant: 'default' },
    under_review: { text: 'The bank decides', variant: 'secondary' },
    won: { text: 'Won', variant: 'outline' },
    lost: { text: 'Lost', variant: 'outline' },
} as const;

export function DisputeStatus({ status }: { status: PaymentDispute['status'] }) {
    const { text, variant } = statuses[status];

    return <Badge variant={variant}>{text}</Badge>;
}
