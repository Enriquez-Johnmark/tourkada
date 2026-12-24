import { usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { StaffForm } from '@/components/staff-form';
import { StaffStatus } from '@/components/staff-status';
import { PortalLayout } from '@/layouts/portal-layout';
import type { SharedProps, StaffMember } from '@/types';

export default function Edit({ member }: { member: StaffMember }) {
    const { auth, errors, site } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/staff/${member.id}`;
    const isSelf = auth?.user.id === member.id;

    return (
        <PortalLayout
            isForm
            title={member.name}
            back={{ href: '/staff', label: 'staff' }}
            badges={<StaffStatus member={member} />}
        >
            <StaffForm key={member.id} member={member} />
            <Section title="Account access">
                <FieldError message={errors.staff} />
                <p className="text-sm text-muted-foreground">
                    Two-step sign-in is {member.two_step_confirmed_at ? 'on' : 'off'}.
                    {!member.two_step_confirmed_at &&
                        ['admin', 'platform_admin'].includes(member.role) &&
                        ' They set it up when they next sign in.'}
                </p>
                {isSelf ? (
                    <p className="text-sm text-muted-foreground">
                        This is your own account. {site.is_platform ? 'Someone else on the team' : 'Another Admin'} has
                        to suspend or delete it.
                    </p>
                ) : (
                    <div className="flex flex-wrap gap-2">
                        {!member.email_verified_at && !member.suspended_at && (
                            <ConfirmButton
                                label="Resend invitation"
                                title={`Send ${member.name} a new invitation?`}
                                description={`It goes to ${member.email}. The earlier link will stop working.`}
                                href={`${path}/invitation`}
                            />
                        )}
                        {member.email_verified_at && !member.suspended_at && (
                            <>
                                <ConfirmButton
                                    label="Send password link"
                                    title={`Send ${member.name} a password link?`}
                                    description={`It goes to ${member.email} and works for 60 minutes. Their current password keeps working until they choose a new one.`}
                                    href={`${path}/password-reset`}
                                />
                                {member.two_step_confirmed_at && (
                                    <ConfirmButton
                                        label="Reset two-step sign-in"
                                        title={`Reset two-step sign-in for ${member.name}?`}
                                        description="Do this when they lost their phone and recovery codes. Speak to them first, because someone else may be asking. They're signed out on every device and can sign in with only a password."
                                        href={`${path}/two-step`}
                                        method="delete"
                                    />
                                )}
                                <ConfirmButton
                                    label="Sign out everywhere"
                                    title={`Sign ${member.name} out on every device?`}
                                    description="They can sign in again with their password."
                                    href={`${path}/sessions`}
                                    method="delete"
                                />
                            </>
                        )}
                        {member.suspended_at ? (
                            <ConfirmButton
                                label="Reinstate"
                                title={`Let ${member.name} sign in again?`}
                                description="They get back the same role and access they had before."
                                href={`${path}/suspension`}
                                method="delete"
                            />
                        ) : (
                            <ConfirmButton
                                label="Suspend"
                                title={`Suspend ${member.name}?`}
                                description="They'll be signed out straight away and can't sign in until someone reinstates them."
                                href={`${path}/suspension`}
                            />
                        )}
                        <ConfirmButton
                            label="Delete account"
                            title={`Delete ${member.name}'s account?`}
                            description="This can't be undone. Their past actions stay in the audit log. To block access for a while, suspend them instead."
                            href={path}
                            method="delete"
                            variant="destructive"
                        />
                    </div>
                )}
            </Section>
        </PortalLayout>
    );
}
