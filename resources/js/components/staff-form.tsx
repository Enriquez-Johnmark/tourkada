import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { roleNames } from '@/lib/format';
import type { Role, StaffMember } from '@/types';

const roleHints: Record<Role, string> = {
    admin: 'Can do everything, including managing staff and reading the audit log.',
    manager: 'Can manage packages. Cannot manage staff or read the audit log.',
    field_staff: 'Will see only the departures they are assigned to.',
};

export function StaffForm({ member }: { member?: StaffMember }) {
    const form = useForm<{ name: string; email: string; role: Role }>({
        name: member?.name ?? '',
        email: member?.email ?? '',
        role: member?.role ?? 'manager',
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
            <Field id="role" label="Role" hint={roleHints[form.data.role]} error={form.errors.role}>
                <Select value={form.data.role} onValueChange={(role) => form.setData('role', role as Role)}>
                    <SelectTrigger id="role" className="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        {Object.entries(roleNames).map(([role, label]) => (
                            <SelectItem key={role} value={role}>
                                {label}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            </Field>
            <div>
                <Button type="submit" disabled={form.processing}>
                    {member ? 'Save changes' : 'Send invitation'}
                </Button>
            </div>
        </form>
    );
}
