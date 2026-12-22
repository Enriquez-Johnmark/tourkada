import { useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { roleNames } from '@/lib/format';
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
            className="grid max-w-md gap-5"
            onSubmit={(event) => {
                event.preventDefault();

                if (member) {
                    form.put(`/staff/${member.id}`, { preserveScroll: true });
                } else {
                    form.post('/staff');
                }
            }}
        >
            <Field id="name" label="Name" error={form.errors.name}>
                <Input
                    id="name"
                    required
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </Field>
            <Field id="email" label="Email" error={form.errors.email}>
                <Input
                    id="email"
                    type="email"
                    required
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                />
            </Field>
            {is_platform || (
                <Field id="role" label="Role" hint={roleHints[form.data.role as CompanyRole]} error={form.errors.role}>
                    <Select value={form.data.role} onValueChange={(role) => form.setData('role', role as Role)}>
                        <SelectTrigger id="role" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {(Object.keys(roleHints) as CompanyRole[]).map((role) => (
                                <SelectItem key={role} value={role}>
                                    {roleNames[role]}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
            )}
            <div>
                <Button type="submit" disabled={form.processing}>
                    {member ? 'Save changes' : 'Send invitation'}
                </Button>
            </div>
        </form>
    );
}
