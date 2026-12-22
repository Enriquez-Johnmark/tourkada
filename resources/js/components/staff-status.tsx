import { Badge } from '@/components/ui/badge';
import type { StaffMember } from '@/types';

export function StaffStatus({ member }: { member: Pick<StaffMember, 'suspended_at' | 'email_verified_at'> }) {
    if (member.suspended_at) {
        return <Badge variant="destructive">Suspended</Badge>;
    }

    return member.email_verified_at ? (
        <Badge variant="secondary">Active</Badge>
    ) : (
        <Badge variant="outline">Invited</Badge>
    );
}
