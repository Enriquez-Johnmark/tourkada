import { Link } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { StaffStatus } from '@/components/staff-status';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { roleNames } from '@/lib/format';
import type { Paginated, StaffMember } from '@/types';

export default function Index({ staff, search }: { staff: Paginated<StaffMember>; search: string }) {
    return (
        <PortalLayout
            title="Staff"
            actions={
                <Button asChild>
                    <Link href="/staff/create">Invite someone</Link>
                </Button>
            }
        >
            <SearchForm href="/staff" search={search} label="Search name or email" />
            {staff.data.length === 0 ? (
                <p className="text-muted-foreground">No staff match “{search}”.</p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead className="hidden sm:table-cell">Email</TableHead>
                                <TableHead>Role</TableHead>
                                <TableHead>Status</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {staff.data.map((member) => (
                                <TableRow key={member.id}>
                                    <TableCell className="font-medium">
                                        <Link
                                            href={`/staff/${member.id}/edit`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {member.name}
                                        </Link>
                                        <p className="max-w-40 truncate font-normal text-muted-foreground sm:hidden">
                                            {member.email}
                                        </p>
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {member.email}
                                    </TableCell>
                                    <TableCell>{roleNames[member.role]}</TableCell>
                                    <TableCell>
                                        <StaffStatus member={member} />
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={staff} />
        </PortalLayout>
    );
}
