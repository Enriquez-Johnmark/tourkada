import { Link, usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { SharedProps } from '@/types';

export default function Support() {
    const { support } = usePage<SharedProps>().props;

    return (
        <PortalLayout
            title="Support access"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <div className="grid max-w-prose gap-3">
                <p>
                    The Tourkada team can't open your account unless you let them. Do this only when you asked them for
                    help.
                </p>
                <p>
                    During a visit they can do what a Manager can, so they see your bookings and guests. They can't
                    change your staff or settings. The{' '}
                    <Link href="/audit-log" className="underline underline-offset-4">
                        audit log
                    </Link>{' '}
                    shows who came, why, and everything they changed.
                </p>
            </div>
            <div>
                {support ? (
                    <ConfirmButton
                        label="Close support access"
                        title="Close support access?"
                        description="Anyone from Tourkada who is in your account is signed out at once."
                        href="/settings/support"
                        method="delete"
                    />
                ) : (
                    <ConfirmButton
                        label="Allow for 24 hours"
                        title="Let Tourkada support in?"
                        description="They can open your account for the next 24 hours. You can close it sooner."
                        href="/settings/support"
                        variant="default"
                    />
                )}
            </div>
        </PortalLayout>
    );
}
