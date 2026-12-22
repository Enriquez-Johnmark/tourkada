import { Link } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { SearchForm } from '@/components/search-form';
import { Badge } from '@/components/ui/badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime } from '@/lib/format';
import { usePollWhileVisible } from '@/lib/poll';
import type { Paginated } from '@/types';

type Show = 'open' | 'mine' | 'resolved';

interface Row {
    id: number;
    reference: string;
    name: string;
    subject: string;
    is_waiting: boolean;
    assignee: string | null;
    last_message_at: string;
}

interface Props {
    conversations: Paginated<Row>;
    show: Show;
    search: string;
}

const filters = [
    { value: 'open', label: 'Open' },
    { value: 'mine', label: 'Mine' },
    { value: 'resolved', label: 'Resolved' },
];

const emptyText: Record<Show, string> = {
    open: 'No customer has an open question. While you keep this page open, the site offers a chat.',
    mine: 'You look after no open conversation.',
    resolved: 'No conversation is resolved yet.',
};

export default function Index({ conversations, show, search }: Props) {
    usePollWhileVisible(10, ['conversations', 'auth']);

    return (
        <PortalLayout title="Messages">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Show"
                    current={show}
                    options={filters}
                    href={(value) => (value === 'open' ? '/messages' : `/messages?show=${value}`)}
                />
                <SearchForm
                    href="/messages"
                    search={search}
                    label="Search messages"
                    filters={show === 'open' ? undefined : { show }}
                />
            </div>
            {conversations.data.length === 0 ? (
                <p className="text-muted-foreground">{search ? 'No conversations match.' : emptyText[show]}</p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Conversation</TableHead>
                                <TableHead className="hidden sm:table-cell">Looked after by</TableHead>
                                <TableHead className="hidden sm:table-cell">Last message</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {conversations.data.map((row) => (
                                <TableRow key={row.id}>
                                    <TableCell className="whitespace-normal">
                                        <span className="flex flex-wrap items-center gap-2">
                                            <Link
                                                href={`/messages/${row.id}`}
                                                className="font-medium break-words underline-offset-4 hover:underline"
                                            >
                                                {row.subject}
                                            </Link>
                                            {row.is_waiting && <Badge>Needs an answer</Badge>}
                                        </span>
                                        <span className="block break-words text-muted-foreground">
                                            {row.name}, {row.reference}
                                        </span>
                                        <span className="block text-muted-foreground sm:hidden">
                                            {formatDateTime(row.last_message_at)}
                                            {row.assignee && `, ${row.assignee}`}
                                        </span>
                                    </TableCell>
                                    <TableCell className="hidden whitespace-normal sm:table-cell">
                                        {row.assignee ?? 'Nobody yet'}
                                    </TableCell>
                                    <TableCell className="hidden sm:table-cell">
                                        {formatDateTime(row.last_message_at)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={conversations} />
        </PortalLayout>
    );
}
