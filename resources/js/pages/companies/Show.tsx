import { useForm, usePage } from '@inertiajs/react';
import { CompanyStatusBadge } from '@/components/company-status';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { StaffStatus } from '@/components/staff-status';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDate, formatDateTime } from '@/lib/format';
import type { Company, SharedProps, StaffMember } from '@/types';

interface Props {
    company: Company;
    url: string;
    /** When the company's permission for a support visit ends, if it gave one. */
    support_until: string | null;
    admins: Omit<StaffMember, 'role'>[];
}

export default function Show({ company, url, support_until, admins }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/companies/${company.id}`;
    const working = admins.filter((admin) => admin.email_verified_at && !admin.suspended_at);

    return (
        <PortalLayout
            title={company.name}
            back={{ href: '/companies', label: 'companies' }}
            badges={<CompanyStatusBadge status={company.status} />}
        >
            <div className="grid gap-5">
                <Section title="Details">
                    <dl className="grid gap-3 text-sm sm:grid-cols-[10rem_1fr]">
                        <Detail label="Web address">
                            {company.status === 'closed' ? (
                                url
                            ) : (
                                <a href={url} className="break-all text-primary underline underline-offset-4">
                                    {url}
                                </a>
                            )}
                        </Detail>
                        <Detail label="Added">{formatDate(company.created_at)}</Detail>
                        <Detail label="Email">{company.contact_email ?? 'Not given yet'}</Detail>
                        <Detail label="Phone">{company.contact_phone ?? 'Not given yet'}</Detail>
                        <Detail label="DOT accreditation">{company.dot_accreditation ?? 'Not given yet'}</Detail>
                    </dl>
                </Section>

                <Section title="Admins">
                    <ul className="divide-y rounded-lg border bg-card text-sm">
                        {admins.map((admin) => (
                            <li key={admin.id} className="flex items-center justify-between gap-4 px-4 py-3">
                                <div className="min-w-0">
                                    <p className="font-medium">{admin.name}</p>
                                    <p className="truncate text-muted-foreground">{admin.email}</p>
                                </div>
                                <StaffStatus member={admin} />
                            </li>
                        ))}
                    </ul>
                    {company.status === 'active' &&
                        (working.length > 1 ? (
                            <p className="max-w-prose text-sm text-muted-foreground">
                                These Admins can invite others and reset each other&rsquo;s two-step sign-in, so nobody
                                needs to be added from here.
                            </p>
                        ) : (
                            <InviteAdmin path={path} hears={working[0]?.name} />
                        ))}
                </Section>

                {company.status === 'active' && (
                    <Section title="Support visit">
                        {support_until ? (
                            <StartVisit path={path} until={support_until} />
                        ) : (
                            <p className="max-w-prose text-sm text-muted-foreground">
                                The company hasn't allowed a visit. Ask an Admin there to open Settings, then Support
                                access.
                            </p>
                        )}
                    </Section>
                )}

                <Section title="Access">
                    <FieldError message={errors.status} />
                    <div className="flex flex-wrap gap-2">
                        {company.status === 'active' && (
                            <ConfirmButton
                                label="Suspend"
                                title={`Suspend ${company.name}?`}
                                description="Nobody can open its site or sign in until you reinstate it. Its records are kept."
                                href={`${path}/suspension`}
                            />
                        )}
                        {company.status === 'suspended' && (
                            <ConfirmButton
                                label="Reinstate"
                                title={`Reinstate ${company.name}?`}
                                description="Its site opens again and its staff can sign in as before."
                                href={`${path}/suspension`}
                                method="delete"
                            />
                        )}
                        {company.status === 'closed' ? (
                            <ConfirmButton
                                label="Reopen"
                                title={`Reopen ${company.name}?`}
                                description="Its site opens again with the same records and staff."
                                href={`${path}/closure`}
                                method="delete"
                            />
                        ) : (
                            <ConfirmButton
                                label="Close company"
                                title={`Close ${company.name}?`}
                                description="Use this when a company leaves Tourkada. Its site stops working. Its records and web address are kept, and you can reopen it."
                                href={`${path}/closure`}
                                variant="destructive"
                            />
                        )}
                    </div>
                </Section>
            </div>
        </PortalLayout>
    );
}

function Detail({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <>
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="-mt-2 min-w-0 sm:mt-0">{children}</dd>
        </>
    );
}

function InviteAdmin({ path, hears }: { path: string; hears?: string }) {
    const { data, setData, post, processing, errors, reset } = useForm({ name: '', email: '' });

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                post(`${path}/admins`, { preserveScroll: true, onSuccess: () => reset() });
            }}
        >
            <p className="max-w-prose text-sm text-muted-foreground">
                If an invitation has expired, enter the same email again to send a new one.
                {hears && ` ${hears} gets an email about it.`}
            </p>
            <Pair>
                <Field id="name" label="Name" error={errors.name}>
                    <Input
                        id="name"
                        required
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                    />
                </Field>
                <Field id="email" label="Email" error={errors.email}>
                    <Input
                        id="email"
                        type="email"
                        required
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                    />
                </Field>
            </Pair>
            <div>
                <Button type="submit" variant="outline" disabled={processing}>
                    Invite an Admin
                </Button>
            </div>
        </form>
    );
}

function StartVisit({ path, until }: { path: string; until: string }) {
    const { data, setData, post, processing, errors } = useForm({ reason: '' });

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                post(`${path}/support-visits`, { preserveScroll: true });
            }}
        >
            <p className="max-w-prose text-sm text-muted-foreground">
                The company allows a visit until {formatDateTime(until)} Philippine time. You can do what a Manager can.
            </p>
            <Field id="reason" label="Reason" hint="The company sees this in its audit log." error={errors.reason}>
                <Textarea
                    id="reason"
                    rows={2}
                    maxLength={500}
                    required
                    aria-invalid={errors.reason ? true : undefined}
                    value={data.reason}
                    onChange={(event) => setData('reason', event.target.value)}
                />
            </Field>
            <div>
                <Button type="submit" variant="outline" disabled={processing}>
                    Start visit
                </Button>
            </div>
        </form>
    );
}
