import { usePage } from '@inertiajs/react';
import { actionNames, Changes, type Fields } from '@/components/changes';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime } from '@/lib/format';
import type { Paginated, SharedProps } from '@/types';

type Area = 'access' | 'staff' | 'package' | 'departure' | 'booking' | 'company' | 'agent' | 'blog' | 'message';

interface Entry {
    id: number;
    actor_name: string | null;
    area: Area;
    action: string;
    subject_label: string | null;
    before: Fields | null;
    after: Fields | null;
    ip_address: string | null;
    created_at: string;
}

interface Props {
    entries: Paginated<Entry>;
    area: Area | null;
    search: string;
}

const areaFilters = [
    { value: null, label: 'Everything' },
    { value: 'access', label: 'Sign-ins' },
    { value: 'staff', label: 'Staff' },
    { value: 'package', label: 'Packages' },
    { value: 'departure', label: 'Departures' },
    { value: 'booking', label: 'Bookings' },
    { value: 'agent', label: 'Agents' },
    { value: 'blog', label: 'Blog and news' },
    { value: 'message', label: 'Messages' },
    { value: 'company', label: 'Settings' },
];

const platformFilters = [
    { value: null, label: 'Everything' },
    { value: 'access', label: 'Sign-ins' },
    { value: 'staff', label: 'Staff' },
    { value: 'company', label: 'Companies' },
];

const isAboutActor = (entry: Entry) =>
    entry.action === 'invitation_accepted' || (entry.area === 'access' && entry.actor_name !== null);

export default function Index({ entries, area, search }: Props) {
    const { is_platform } = usePage<SharedProps>().props.site;

    return (
        <PortalLayout title="Audit log">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Type of activity"
                    current={area}
                    options={is_platform ? platformFilters : areaFilters}
                    href={(value) => (value ? `/audit-log?area=${value}` : '/audit-log')}
                />
                <SearchForm
                    href="/audit-log"
                    search={search}
                    label={is_platform ? 'Search person or company' : 'Search person or record'}
                    filters={area ? { area } : undefined}
                />
            </div>
            <p className="text-sm text-muted-foreground">
                Times are Philippine time. Entries can't be edited or deleted. When you delete a guest's details, their
                name leaves this list too.
            </p>
            {entries.data.length === 0 ? (
                <p className="text-muted-foreground">No activity matches.</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {entries.data.map((entry) => (
                        <li key={entry.id} className="grid gap-2 px-4 py-3">
                            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-sm">
                                <p>
                                    <Sentence entry={entry} />
                                </p>
                                <p className="text-xs text-muted-foreground tabular-nums">
                                    {formatDateTime(entry.created_at)}
                                    {entry.ip_address && ` · ${entry.ip_address}`}
                                </p>
                            </div>
                            <Changes before={entry.before} after={entry.after} />
                        </li>
                    ))}
                </ul>
            )}
            <Pagination page={entries} />
        </PortalLayout>
    );
}

function Sentence({ entry }: { entry: Entry }) {
    const action = actionNames[entry.action] ?? entry.action;

    if (isAboutActor(entry)) {
        return (
            <>
                <strong className="font-medium">{entry.actor_name}</strong> {action}
            </>
        );
    }

    if (entry.area === 'access') {
        return (
            <>
                {action} <strong className="font-medium">{entry.subject_label}</strong>
            </>
        );
    }

    return (
        <>
            <strong className="font-medium">{entry.actor_name ?? 'The server'}</strong> {action}{' '}
            <strong className="font-medium">{entry.subject_label}</strong>
        </>
    );
}
