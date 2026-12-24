import { Link } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDays, formatTime, formatWeekdays } from '@/lib/format';
import type { DepartureSchedule, Paginated } from '@/types';

export default function Index({ schedules, today }: { schedules: Paginated<DepartureSchedule>; today: string }) {
    return (
        <PortalLayout
            title="Schedules"
            back={{ href: '/departures', label: 'departures' }}
            actions={
                <Button asChild>
                    <Link href="/schedules/create">New schedule</Link>
                </Button>
            }
        >
            {schedules.data.length === 0 ? (
                <p className="max-w-prose text-muted-foreground">
                    No schedules yet. Create one to put a package on many dates at once, such as every Monday and Friday
                    until June.
                </p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Schedule</TableHead>
                                <TableHead>Days</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {schedules.data.map((schedule) => (
                                <TableRow key={schedule.id}>
                                    <TableCell className="whitespace-normal">
                                        <Link
                                            href={`/schedules/${schedule.id}/edit`}
                                            className="font-medium underline-offset-4 hover:underline"
                                        >
                                            {schedule.tour_package.title}
                                        </Link>
                                        <p className="text-muted-foreground">
                                            {formatDays(schedule.starts_on, schedule.ends_on)}
                                        </p>
                                    </TableCell>
                                    <TableCell className="whitespace-normal">
                                        {formatWeekdays(schedule.weekdays)},{' '}
                                        {formatTime(schedule.departure_time, schedule.tour_package.time_zone)}{' '}
                                        {schedule.ends_on < today && <Badge variant="secondary">Ended</Badge>}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={schedules} />
        </PortalLayout>
    );
}
