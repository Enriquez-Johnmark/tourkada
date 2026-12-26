import { Link } from '@inertiajs/react';
import { ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { type Shortage, shortageText } from '@/components/departure-vehicles';
import { leftText } from '@/components/seats-left';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, plural } from '@/lib/format';
import type { Taken } from '@/types';

interface Trip {
    id: number;
    title: string;
    meeting_point: string | null;
    departs_on: string;
    last_day: string;
    departure_time: string;
    time_zone: string;
    decision_on: string;
    min_pax: number;
    capacity: number;
    seats: Taken;
    staff: string[];
}

interface Task {
    href: string;
    text: string;
    detail?: string;
}

interface Props {
    today: string;
    now: (Trip & { unmarked: number })[];
    coming: Trip[];
    /** Below their minimum when the day to decide has come. */
    undecided: Trip[];
    /** More guests than the vans or the boats have seats. */
    crowded: (Trip & { shortages: Shortage[] })[];
    /** Trips that ended and nobody completed. */
    unfinished: Trip[];
    more_unfinished: number;
    waiting: {
        incidents: { id: number; title: string; departs_on: string }[];
        messages: number;
        payments: number;
        /** Online payments that differ from the provider's, and disputes to answer. */
        to_match: number;
        requests: number;
        held: number;
        invoices: number;
        failed_emails: number;
    };
}

export default function Today({ today, now, coming, undecided, crowded, unfinished, more_unfinished, waiting }: Props) {
    const everything: (Task | false)[] = [
        ...waiting.incidents.map((trip) => ({
            href: `/departures/${trip.id}/reports`,
            text: `Read about an incident on ${trip.title} of ${formatDay(trip.departs_on)}`,
        })),
        ...undecided.map((trip) => ({
            href: `/departures/${trip.id}/edit`,
            text: `Decide whether ${trip.title} on ${formatDay(trip.departs_on)} runs`,
            detail: `${trip.seats.confirmed} of at least ${plural(trip.min_pax, 'guest')} confirmed`,
        })),
        ...crowded.map((trip) => ({
            href: `/departures/${trip.id}/edit`,
            text: `Find more seats for ${trip.title} on ${formatDay(trip.departs_on)}`,
            detail: trip.shortages
                .map((shortage) => shortageText(shortage, trip.seats.confirmed + trip.seats.held))
                .join(' '),
        })),
        waiting.messages > 0 && {
            href: '/messages',
            text: `Answer ${plural(waiting.messages, 'message')}`,
        },
        waiting.payments > 0 && {
            href: '/payments',
            text: `Check ${plural(waiting.payments, 'payment')}`,
            detail: 'Guests say they paid',
        },
        waiting.to_match > 0 && {
            href: '/payments/online',
            text: `Look at ${plural(waiting.to_match, 'online payment')}`,
            detail: "Money that went back, or a guest's bank that asks for it",
        },
        waiting.requests > 0 && {
            href: '/bookings?show=requests',
            text: `Answer requests on ${plural(waiting.requests, 'booking')}`,
            detail: 'To cancel, to move or for a discount',
        },
        waiting.held > 0 && {
            href: '/bookings?show=held',
            text: `Confirm ${plural(waiting.held, 'booking')} or let the seats go`,
        },
        waiting.invoices > 0 && {
            href: '/invoices',
            text: `Write the invoice of ${plural(waiting.invoices, 'booking')}`,
        },
        waiting.failed_emails > 0 && {
            href: '/emails?show=failed',
            text: `Look at ${plural(waiting.failed_emails, 'email')} that didn't arrive`,
        },
        ...unfinished.map((trip) => ({
            href: `/departures/${trip.id}/edit`,
            text: `Complete ${trip.title} of ${formatDay(trip.departs_on)}`,
        })),
        more_unfinished > 0 && {
            href: '/departures?show=past',
            text: `Complete ${plural(more_unfinished, 'more trip')} that ended`,
        },
    ];
    const tasks = everything.filter((task) => task !== false);

    return (
        <PortalLayout title={formatDay(today)}>
            <Part title="Trips today">
                {now.length === 0 ? (
                    <p className="text-muted-foreground">No trips today.</p>
                ) : (
                    <List>
                        {now.map((trip) => (
                            <Row key={trip.id} href={`/departures/${trip.id}/check-in`}>
                                <span className="font-semibold">{trip.title}</span>
                                <span>
                                    {trip.departs_on === today
                                        ? formatTime(trip.departure_time, trip.time_zone)
                                        : `Until ${formatDay(trip.last_day)}`}
                                    {trip.meeting_point && `, ${trip.meeting_point}`}
                                </span>
                                <span className="text-sm">
                                    {plural(trip.seats.confirmed, 'guest')}
                                    {trip.unmarked > 0 && `, ${trip.unmarked} not marked yet`}
                                    {'. '}
                                    <Staff names={trip.staff} />
                                </span>
                            </Row>
                        ))}
                    </List>
                )}
                {now.some((trip) => trip.departs_on === today) && (
                    <Link href="/cancelled-days/create" className="w-fit py-1 text-sm underline underline-offset-4">
                        Bad weather? Cancel the trips of a day
                    </Link>
                )}
            </Part>
            <Part title="Waiting for you">
                {tasks.length === 0 ? (
                    <p className="text-muted-foreground">Nothing waits for you.</p>
                ) : (
                    <List>
                        {tasks.map((task) => (
                            <Row key={task.href} href={task.href}>
                                <span className="font-medium">{task.text}</span>
                                {task.detail && <span className="text-sm text-muted-foreground">{task.detail}</span>}
                            </Row>
                        ))}
                    </List>
                )}
            </Part>
            <Part title="Next 7 days">
                {coming.length === 0 ? (
                    <p className="text-muted-foreground">
                        No trips on sale.{' '}
                        <Link href="/departures/create" className="underline underline-offset-4">
                            Add a departure
                        </Link>
                    </p>
                ) : (
                    <List>
                        {coming.map((trip) => (
                            <Row key={trip.id} href={`/departures/${trip.id}/edit`}>
                                <span className="font-medium">{trip.title}</span>
                                <span>
                                    {formatDay(trip.departs_on)}, {formatTime(trip.departure_time, trip.time_zone)}
                                </span>
                                <span className="text-sm tabular-nums">
                                    {plural(trip.seats.confirmed, 'guest')} confirmed, {trip.seats.held} held,{' '}
                                    {leftText(trip.capacity - trip.seats.confirmed - trip.seats.held).toLowerCase()}
                                    {'. '}
                                    <Staff names={trip.staff} />
                                </span>
                            </Row>
                        ))}
                    </List>
                )}
            </Part>
            <p className="text-sm text-muted-foreground">Times are Philippine time.</p>
        </PortalLayout>
    );
}

function Part({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="grid gap-3">
            <h2 className="font-semibold">{title}</h2>
            {children}
        </section>
    );
}

function List({ children }: { children: ReactNode }) {
    return <ul className="divide-y rounded-lg border bg-card">{children}</ul>;
}

function Row({ href, children }: { href: string; children: ReactNode }) {
    return (
        <li>
            <Link
                href={href}
                className="flex min-h-14 items-center justify-between gap-4 px-4 py-3 hover:bg-accent focus-visible:-outline-offset-2"
            >
                <span className="grid gap-0.5">{children}</span>
                <ChevronRight aria-hidden className="size-5 shrink-0" />
            </Link>
        </li>
    );
}

function Staff({ names }: { names: string[] }) {
    return names.length > 0 ? `Run by ${names.join(' and ')}` : <strong>Nobody runs it yet</strong>;
}
