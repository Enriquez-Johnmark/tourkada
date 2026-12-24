import { Link, usePage } from '@inertiajs/react';
import { Notice } from '@/components/notice';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, plural } from '@/lib/format';
import type { Newsletter, Paginated, SharedProps } from '@/types';

interface Props {
    newsletters: Paginated<Newsletter>;
    /** How many said yes. */
    subscribers: number;
    is_on: boolean;
}

export default function Index({ newsletters, subscribers, is_on }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <PortalLayout
            title="News by email"
            actions={
                <Button asChild>
                    <Link href="/newsletters/create">Write news</Link>
                </Button>
            }
        >
            {!is_on && (
                <Notice>
                    Your site doesn't ask anyone yet whether they want news.{' '}
                    {auth?.can.manage_company ? (
                        <Link href="/settings/site/features" className="underline underline-offset-4">
                            Turn it on in the settings
                        </Link>
                    ) : (
                        'An Admin can turn it on in the settings.'
                    )}
                </Notice>
            )}
            <p>
                {subscribers === 0
                    ? 'Nobody gets your news yet. People ask for it on your site or when they book.'
                    : `${plural(subscribers, 'person gets', 'people get')} your news. Each of them said yes from their own inbox.`}
            </p>
            {newsletters.data.length > 0 && (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Subject</TableHead>
                                <TableHead>Sent</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {newsletters.data.map(({ id, subject, sent_at, recipients }) => (
                                <TableRow key={id}>
                                    <TableCell className="font-medium whitespace-normal">
                                        <Link
                                            href={`/newsletters/${id}/edit`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {subject}
                                        </Link>
                                    </TableCell>
                                    <TableCell className="whitespace-normal">
                                        {sent_at
                                            ? `${formatDateTime(sent_at)}, to ${plural(recipients ?? 0, 'person', 'people')}`
                                            : 'Draft'}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={newsletters} />
        </PortalLayout>
    );
}
