import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BoatDay } from '@/components/boat-day';
import { ReasonButton } from '@/components/reason-button';
import { CopyLink } from '@/components/copy-link';
import { ConfirmButton } from '@/components/confirm-button';
import { DepartureForm } from '@/components/departure-form';
import { DepartureGroupChat } from '@/components/departure-group-chat';
import { DepartureStaff, type StaffChoice } from '@/components/departure-staff';
import { DepartureStatusBadge } from '@/components/departure-status';
import { DepartureVehicles, type VehicleChoice } from '@/components/departure-vehicles';
import { FieldError } from '@/components/field';
import { RideTime, RideVan } from '@/components/ride-changes';
import type { Van } from '@/components/ride-form';
import { SeatsLeft } from '@/components/seats-left';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import type { PackageChoice } from '@/components/package-select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatTime, zoneName, plural } from '@/lib/format';
import type { Departure, SharedProps, Taken } from '@/types';

interface Props {
    departure: Departure;
    packages: PackageChoice[];
    staff: StaffChoice[];
    vehicles: VehicleChoice[];
    today: string;
    has_left: boolean;
    seats: Taken;
    takes_bookings: boolean;
    needs_decision: boolean;
    has_date_change: boolean;
    /** Confirmed guests nobody has marked as arrived or no-show. */
    unmarked: number;
    /** Opens the booking page of a private trip. */
    private_link: string | null;
    group_chat_url: string | null;
    /** The boat that its group has to itself. */
    boat: string | null;
    /** The free vans that a ride can change to. */
    other_vans: Van[];
    /** How many things its guides reported. */
    reports: number;
}

export default function Edit(props: Props) {
    const {
        departure,
        packages,
        staff,
        vehicles,
        today,
        has_left,
        seats,
        takes_bookings,
        needs_decision,
        has_date_change,
        unmarked,
        private_link,
        group_chat_url,
        boat,
        other_vans,
        reports,
    } = props;
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const { status, tour_package: tour } = departure;
    const isRide = departure.busy_from !== null;
    const path = `/departures/${departure.id}`;
    const day = formatDay(departure.departs_on);
    const taken = seats.confirmed + seats.held;
    const isOpen = status === 'scheduled' || status === 'confirmed';

    return (
        <PortalLayout
            title={tour.title}
            actions={
                <>
                    {departure.is_private && (
                        <Badge variant="outline">{isRide ? 'Private van' : boat ? 'Whole boat' : 'Private'}</Badge>
                    )}
                    <DepartureStatusBadge status={status} />
                    {status === 'draft' && (
                        <>
                            {tour.status === 'published' && !has_left && (
                                <ConfirmButton
                                    label="Schedule"
                                    title={`Schedule this trip for ${day}?`}
                                    description="Its package, date and time can't change after this. Save any changes on this page first."
                                    href={`${path}/publication`}
                                    variant="default"
                                />
                            )}
                            <ConfirmButton
                                label="Delete draft"
                                title={`Delete the draft for ${day}?`}
                                description="This can't be undone."
                                href={path}
                                method="delete"
                            />
                        </>
                    )}
                    {status === 'scheduled' && !departure.is_moving && !boat && (
                        <ConfirmButton
                            label="Confirm"
                            title={`Confirm the trip on ${day}?`}
                            description="This says the trip will run, whatever the number of guests."
                            href={`${path}/confirmation`}
                            variant="default"
                        />
                    )}
                    {(status === 'confirmed' || (boat && status === 'scheduled')) &&
                        has_left &&
                        !departure.is_moving && (
                            <ConfirmButton
                                label="Complete"
                                title={`Complete the trip on ${day}?`}
                                description={
                                    unmarked > 0
                                        ? `${plural(unmarked, "guest isn't", "guests aren't")} marked as arrived or no-show. Marks can't change after this.`
                                        : 'Do this when the trip has run. Nothing about it can change after this.'
                                }
                                href={`${path}/completion`}
                                variant="default"
                            />
                        )}
                    {isOpen && (
                        <ReasonButton
                            label="Cancel departure"
                            title={`Cancel the trip on ${day}?`}
                            description={
                                taken > 0
                                    ? `${plural(taken, 'seat is', 'seats are')} taken. These guests get an email with your reason, and choose another date or a full refund. This can't be undone.`
                                    : "This can't be undone. The departure stays in your records under Cancelled."
                            }
                            hint="Such as weather, safety or too few guests."
                            keep="Keep departure"
                            href={`${path}/cancellation`}
                        />
                    )}
                </>
            }
        >
            <p className="text-muted-foreground">
                {day}, {formatTime(departure.departure_time)} {zoneName(departure.time_zone)}
                {boat && `. A group has ${boat} to itself`}
                {departure.departure_schedule_id && (
                    <>
                        {'. Created by a '}
                        <Link
                            href={`/schedules/${departure.departure_schedule_id}/edit`}
                            className="text-foreground underline underline-offset-4"
                        >
                            schedule
                        </Link>
                    </>
                )}
            </p>
            {status !== 'draft' && (
                <div className="flex flex-wrap items-center gap-x-4 gap-y-3 rounded-lg border bg-card px-4 py-3">
                    <SeatsLeft seats={seats} capacity={departure.capacity} />
                    <div className="flex flex-wrap gap-2 sm:ml-auto">
                        <Button variant="outline" asChild>
                            <Link href={`${path}/guests`}>Guest list</Link>
                        </Button>
                        <Button variant="outline" asChild>
                            <Link href={`${path}/check-in`}>Check in</Link>
                        </Button>
                        {tour.itinerary.length > 1 && (
                            <Button variant="outline" asChild>
                                <Link href={`${path}/rooms`}>Rooms</Link>
                            </Button>
                        )}
                        <Button variant="outline" asChild>
                            <Link href={`${path}/costs`}>Costs</Link>
                        </Button>
                        {reports > 0 && (
                            <Button variant="outline" asChild>
                                <Link href={`${path}/reports`}>Trip report ({reports})</Link>
                            </Button>
                        )}
                        <Button variant="outline" asChild>
                            <Link href={`${path}/emails`}>Email guests</Link>
                        </Button>
                        {(has_date_change || (takes_bookings && taken > 0 && !boat)) && (
                            <Button variant="outline" asChild>
                                <Link href={`${path}/date-change`}>
                                    {departure.is_moving || status === 'cancelled' || status === 'moved'
                                        ? 'See answers'
                                        : 'Move guests'}
                                </Link>
                            </Button>
                        )}
                        {takes_bookings && (!boat || taken === 0) && (
                            <Button variant="outline" asChild>
                                <Link href={`${path}/bookings/create`}>New booking</Link>
                            </Button>
                        )}
                    </div>
                </div>
            )}
            <FieldError message={errors.status} />
            {needs_decision && (
                <Notice>
                    This trip has {seats.confirmed} of at least {departure.min_pax} confirmed guests, and its decision
                    date is {formatDay(departure.decision_on)}. Confirm it anyway
                    {taken > 0 ? ', move its guests to another date' : ''} or cancel it.
                </Notice>
            )}
            {isOpen && takes_bookings && private_link && <PrivateLink link={private_link} />}
            {departure.is_moving && (
                <Notice>Its guests are asked to move to another date, so it takes no bookings.</Notice>
            )}
            {status === 'draft' && tour.status !== 'published' && (
                <Notice>Before you can schedule this departure, publish its package.</Notice>
            )}
            {status === 'draft' && tour.status === 'published' && has_left && (
                <Notice>This date has passed. Choose a later one before you schedule it.</Notice>
            )}
            {status === 'cancelled' && <Notice>Cancelled. Reason: {departure.cancellation_reason}</Notice>}
            {status === 'draft' || isOpen ? (
                <>
                    {boat && isRide ? (
                        takes_bookings &&
                        taken > 0 && (
                            <>
                                <RideTime
                                    key={`${departure.departs_on} ${departure.departure_time}`}
                                    departure={departure}
                                    today={today}
                                />
                                <RideVan id={departure.id} van={boat} others={other_vans} />
                            </>
                        )
                    ) : boat ? (
                        takes_bookings &&
                        taken > 0 && (
                            <BoatDay
                                key={departure.departs_on}
                                id={departure.id}
                                boat={boat}
                                today={today}
                                departsOn={departure.departs_on}
                            />
                        )
                    ) : (
                        <DepartureForm
                            key={`${departure.id}-${status}`}
                            packages={packages}
                            today={today}
                            departure={departure}
                        />
                    )}
                    <DepartureStaff id={departure.id} staff={staff} />
                    {!isRide && (
                        <>
                            <DepartureVehicles id={departure.id} vehicles={vehicles} guests={taken} />
                            <DepartureGroupChat id={departure.id} link={group_chat_url} />
                        </>
                    )}
                </>
            ) : (
                <dl className="grid gap-x-4 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]">
                    <dt className="text-muted-foreground">Minimum guests</dt>
                    <dd className="tabular-nums">{departure.min_pax}</dd>
                    <dt className="text-muted-foreground">Capacity</dt>
                    <dd className="tabular-nums">{departure.capacity}</dd>
                    <dt className="text-muted-foreground">Decision date</dt>
                    <dd>{formatDay(departure.decision_on)}</dd>
                    <dt className="text-muted-foreground">Staff</dt>
                    <dd>
                        {staff
                            .filter((person) => person.is_assigned)
                            .map((person) => person.name)
                            .join(', ') || 'Nobody was chosen'}
                    </dd>
                </dl>
            )}
        </PortalLayout>
    );
}

/** Whoever has this link can book, so it goes only to the group. */
function PrivateLink({ link }: { link: string }) {
    return (
        <section aria-labelledby="link" className="grid gap-3 rounded-lg border bg-card px-4 py-4">
            <h2 id="link" className="font-semibold">
                Link to book this private trip
            </h2>
            <p className="max-w-prose text-sm">
                Send it only to the group. They see the date, the price and your terms, and book their seats.
            </p>
            <CopyLink link={link} label="Link" />
        </section>
    );
}

function Notice({ children }: { children: ReactNode }) {
    return <p className="rounded-md border bg-card px-3 py-2 text-sm">{children}</p>;
}
