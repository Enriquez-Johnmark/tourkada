import { Link, usePage } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { FilterTabs } from '@/components/filter-tabs';
import { GuestEmails } from '@/components/guest-emails';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import type { GuestEmail, Paginated, SharedProps } from '@/types';

type Row = GuestEmail & { booking: { id: number; reference: string; lead_guest: string | null } };

interface Props {
    emails: Paginated<Row>;
    show: 'all' | 'failed';
    failed: number;
}

export default function Index({ emails, show, failed }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;

    return (
        <PortalLayout
            title="Emails"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/bookings">Back to bookings</Link>
                </Button>
            }
        >
            <FilterTabs
                label="Emails to show"
                current={show}
                options={[
                    { value: 'all', label: 'All' },
                    { value: 'failed', label: failed > 0 ? `Not delivered (${failed})` : 'Not delivered' },
                ]}
                href={(value) => (value === 'failed' ? '/emails?show=failed' : '/emails')}
            />
            <FieldError message={errors.status} />
            {emails.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {show === 'failed' ? 'Every email was sent.' : 'No guest has been emailed yet.'}
                </p>
            ) : (
                <GuestEmails
                    emails={emails.data}
                    about={({ booking }) => (
                        <p>
                            <Link href={`/bookings/${booking.id}`} className="underline underline-offset-4">
                                {booking.reference}
                            </Link>
                            {booking.lead_guest && `, ${booking.lead_guest}`}
                        </p>
                    )}
                />
            )}
            <Pagination page={emails} />
            <p className="text-sm text-muted-foreground">Times are Philippine time.</p>
        </PortalLayout>
    );
}
