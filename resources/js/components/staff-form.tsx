import { useForm, usePage } from '@inertiajs/react';
import { ChoiceList, RadioChoice } from '@/components/choice';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { roleNames } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Role, SharedProps, StaffMember } from '@/types';

type CompanyRole = Exclude<Role, 'platform_admin' | 'support'>;

const roleHints: Record<CompanyRole, string> = {
    admin: 'Can do everything, including managing staff, company settings and reading the audit log.',
    manager: 'Runs packages, departures and bookings. Cannot manage staff or read the audit log.',
    field_staff: 'Sees only the departures they run, and checks guests in.',
    agent: 'Someone outside the company who books for their own customers. Sees only those bookings.',
};

export function StaffForm({ member }: { member?: StaffMember }) {
    const { is_platform } = usePage<SharedProps>().props.site;
    const form = useForm<{ name: string; email: string; role: Role }>({
        name: member?.name ?? '',
        email: member?.email ?? '',
        role: member?.role ?? (is_platform ? 'platform_admin' : 'manager'),
    });

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();

                if (member) {
                    form.put(`/staff/${member.id}`, { preserveScroll: true, onError: focusFirstError });
                } else {
                    form.post('/staff', { onError: focusFirstError });
                }
            }}
        >
            <Section title="Who">
                <Pair>
                    <Field id="name" label="Name" error={form.errors.name}>
                        <Input
                            id="name"
                            aria-invalid={form.errors.name ? true : undefined}
                            required
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </Field>
                    <Field id="email" label="Email" error={form.errors.email}>
                        <Input
                            id="email"
                            aria-invalid={form.errors.email ? true : undefined}
                            type="email"
                            required
                            value={form.data.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                        />
                    </Field>
                </Pair>
            </Section>
            {is_platform || (
                <Section title="Role">
                    <ChoiceList title="What can they do?" error={form.errors.role}>
                        {(Object.keys(roleHints) as CompanyRole[]).map((role) => (
                            <RadioChoice
                                key={role}
                                name="role"
                                title={roleNames[role]}
                                checked={form.data.role === role}
                                onSelect={() => form.setData('role', role)}
                            >
                                {roleHints[role]}
                            </RadioChoice>
                        ))}
                    </ChoiceList>
                </Section>
            )}
            <SaveBar
                label={member ? 'Save changes' : 'Send invitation'}
                processing={form.processing}
                isDirty={form.isDirty}
                error={form.hasErrors ? 'Check the marked fields.' : null}
            />
        </form>
    );
}
