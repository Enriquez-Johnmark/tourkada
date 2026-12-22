import { usePage } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay, formatPesos, formatTime, formatWeekdays } from '@/lib/format';
import type { Paginated, SharedProps } from '@/types';

type Area = 'access' | 'staff' | 'package' | 'departure' | 'company';
type Fields = Record<string, unknown>;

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
    { value: 'company', label: 'Settings' },
];

const platformFilters = [
    { value: null, label: 'Everything' },
    { value: 'access', label: 'Sign-ins' },
    { value: 'company', label: 'Companies' },
];

const actionNames: Record<string, string> = {
    logged_in: 'signed in',
    login_failed: 'Failed sign-in for',
    login_blocked: 'was refused: account suspended',
    login_throttled: 'Too many sign-in attempts for',
    logged_out: 'signed out',
    password_reset: 'chose a new password',
    invitation_accepted: 'accepted their invitation',
    staff_invited: 'added',
    staff_invitation_resent: 'resent the invitation to',
    staff_password_reset_sent: 'sent a password link to',
    staff_updated: 'edited',
    staff_suspended: 'suspended',
    staff_reinstated: 'reinstated',
    staff_signed_out: 'signed out every device of',
    staff_deleted: 'deleted the account of',
    package_created: 'created',
    package_updated: 'edited',
    package_published: 'published',
    package_unpublished: 'unpublished',
    package_archived: 'archived',
    package_restored: 'restored',
    departure_created: 'created',
    departure_updated: 'edited',
    departure_scheduled: 'scheduled',
    departure_confirmed: 'confirmed',
    departure_completed: 'completed',
    departure_cancelled: 'cancelled',
    departure_staff_changed: 'changed the staff of',
    departure_deleted: 'deleted the draft',
    schedule_created: 'created the schedule for',
    schedule_updated: 'edited the schedule for',
    schedule_deleted: 'deleted the schedule for',
    blackout_added: 'added blackout dates for',
    blackout_removed: 'removed blackout dates for',
    company_created: 'added',
    company_updated: 'changed the settings of',
    company_suspended: 'suspended',
    company_reinstated: 'reinstated',
    company_closed: 'closed',
    company_reopened: 'reopened',
};

const fieldNames: Record<string, string> = {
    min_pax: 'Minimum guests',
    max_pax: 'Maximum guests',
    departs_on: 'Date',
    decision_on: 'Decision date',
    starts_on: 'First day',
    ends_on: 'Last day',
};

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
                Times are Philippine time. Entries can't be edited or deleted.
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

function Changes({ before, after }: { before: Fields | null; after: Fields | null }) {
    const fields = Object.keys(after ?? before ?? {});

    if (fields.length === 0) {
        return null;
    }

    return (
        <details className="text-sm">
            <summary className="w-fit cursor-pointer text-muted-foreground hover:text-foreground">
                {before && after ? `${fields.length} ${fields.length === 1 ? 'field' : 'fields'} changed` : 'Details'}
            </summary>
            <dl className="mt-2 grid gap-2">
                {fields.map((field) => (
                    <div key={field} className="grid gap-x-4 sm:grid-cols-[12rem_1fr]">
                        <dt className="text-muted-foreground">{fieldName(field)}</dt>
                        <dd className="min-w-0 break-words whitespace-pre-wrap">
                            {before && after && (
                                <>
                                    <del className="text-muted-foreground">{displayValue(field, before[field])}</del>
                                    {' → '}
                                </>
                            )}
                            {displayValue(field, (after ?? before)?.[field])}
                        </dd>
                    </div>
                ))}
            </dl>
        </details>
    );
}

function fieldName(field: string): string {
    if (field in fieldNames) {
        return fieldNames[field];
    }

    const words = field.replace(/_centavos$/, '').replaceAll('_', ' ');

    return words.charAt(0).toUpperCase() + words.slice(1);
}

function displayValue(field: string, value: unknown): string {
    if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) {
        return '(empty)';
    }

    if (field.endsWith('_centavos') && typeof value === 'number') {
        return formatPesos(value);
    }

    if (field.endsWith('_at') && typeof value === 'string') {
        return formatDateTime(value);
    }

    if (field.endsWith('_on') && typeof value === 'string') {
        return formatDay(value);
    }

    if (field === 'weekdays' && Array.isArray(value)) {
        return formatWeekdays(value);
    }

    if (field === 'departure_time' && typeof value === 'string') {
        return formatTime(value);
    }

    if (Array.isArray(value)) {
        return value.map((item) => displayValue(field, item)).join('\n');
    }

    if (typeof value === 'object') {
        return Object.entries(value)
            .map(([key, item]) => displayValue(key, item))
            .join(': ');
    }

    return typeof value === 'string' ? value : JSON.stringify(value);
}
