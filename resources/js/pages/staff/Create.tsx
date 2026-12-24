import { StaffForm } from '@/components/staff-form';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create() {
    return (
        <PortalLayout isForm title="Invite someone" back={{ href: '/staff', label: 'staff' }}>
            <p className="text-muted-foreground">
                They'll get an email with a link to choose their own password. It works for 72 hours.
            </p>
            <StaffForm />
        </PortalLayout>
    );
}
