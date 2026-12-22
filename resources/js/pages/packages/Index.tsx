import { Link } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { PackageStatusBadge } from '@/components/package-status';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatPesos } from '@/lib/format';
import type { PackageStatus, Paginated, TourPackage } from '@/types';

interface Props {
    packages: Paginated<TourPackage>;
    status: PackageStatus | null;
    search: string;
}

const statusFilters = [
    { value: null, label: 'Current' },
    { value: 'draft', label: 'Drafts' },
    { value: 'published', label: 'Published' },
    { value: 'archived', label: 'Archived' },
];

export default function Index({ packages, status, search }: Props) {
    const isFiltered = status !== null || search !== '';

    return (
        <PortalLayout
            title="Packages"
            actions={
                <Button asChild>
                    <Link href="/packages/create">New package</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Status"
                    current={status}
                    options={statusFilters}
                    href={(value) => (value ? `/packages?status=${value}` : '/packages')}
                />
                <SearchForm
                    href="/packages"
                    search={search}
                    label="Search packages"
                    filters={status ? { status } : undefined}
                />
            </div>
            {packages.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {isFiltered ? 'No packages match.' : 'No packages yet. Create the first one to get started.'}
                </p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Package</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="text-right">Price per person</TableHead>
                                <TableHead className="hidden text-right sm:table-cell">Guests</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {packages.data.map((tour) => (
                                <TableRow key={tour.id}>
                                    <TableCell className="font-medium whitespace-normal">
                                        <Link
                                            href={`/packages/${tour.id}/edit`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {tour.title}
                                        </Link>
                                    </TableCell>
                                    <TableCell>
                                        <PackageStatusBadge status={tour.status} />
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {formatPesos(tour.base_price_centavos)}
                                    </TableCell>
                                    <TableCell className="hidden text-right tabular-nums sm:table-cell">
                                        {tour.min_pax}–{tour.max_pax}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={packages} />
        </PortalLayout>
    );
}
