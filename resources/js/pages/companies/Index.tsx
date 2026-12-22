import { Link } from '@inertiajs/react';
import { CompanyStatusBadge } from '@/components/company-status';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDate } from '@/lib/format';
import type { Company, CompanyStatus, Paginated } from '@/types';

interface Props {
    companies: Paginated<Company>;
    status: CompanyStatus | null;
    search: string;
    domain: string;
}

const statusFilters = [
    { value: null, label: 'Current' },
    { value: 'active', label: 'Active' },
    { value: 'suspended', label: 'Suspended' },
    { value: 'closed', label: 'Closed' },
];

export default function Index({ companies, status, search, domain }: Props) {
    const isFiltered = status !== null || search !== '';

    return (
        <PortalLayout
            title="Companies"
            actions={
                <Button asChild>
                    <Link href="/companies/create">Add a company</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Status"
                    current={status}
                    options={statusFilters}
                    href={(value) => (value ? `/companies?status=${value}` : '/companies')}
                />
                <SearchForm
                    href="/companies"
                    search={search}
                    label="Search companies"
                    filters={status ? { status } : undefined}
                />
            </div>
            {companies.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {isFiltered
                        ? 'No companies match.'
                        : 'No companies yet. Add the first one and we’ll invite its Admin by email.'}
                </p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Company</TableHead>
                                <TableHead className="hidden sm:table-cell">Web address</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="hidden sm:table-cell">Added</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {companies.data.map((company) => (
                                <TableRow key={company.id}>
                                    <TableCell className="font-medium whitespace-normal">
                                        <Link
                                            href={`/companies/${company.id}`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {company.name}
                                        </Link>
                                        <p className="font-normal break-all text-muted-foreground sm:hidden">
                                            {company.slug}.{domain}
                                        </p>
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {company.slug}.{domain}
                                    </TableCell>
                                    <TableCell>
                                        <CompanyStatusBadge status={company.status} />
                                    </TableCell>
                                    <TableCell className="hidden tabular-nums sm:table-cell">
                                        {formatDate(company.created_at)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={companies} />
        </PortalLayout>
    );
}
