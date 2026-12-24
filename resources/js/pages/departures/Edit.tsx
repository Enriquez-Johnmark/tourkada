import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BoatDay } from '@/components/boat-day';
import { ChangeList, ChangeRow } from '@/components/change-list';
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
import { rideStops } from '@/components/ride-stops';
import { SeatsLeft } from '@/components/seats-left';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import type { PackageChoice } from '@/components/package-select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatPesos, formatTime, plural, zoneName } from '@/lib/format';
import type { Departure, RideDetails, SharedProps, Taken } from '@/types';

interface Group {
    booking_id: number;
    reference: string;
    name: string;
    contact_number: string | null;
    guests: number;
    is_held: boolean;
    ride: RideDetails | null;
}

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
    /** Who has it to themselves, while they are coming. */
    group: Group | null;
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
        group,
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
    const canChange = isOpen || status === 'draft';
    const canMoveGroup = isOpen && takes_bookings && taken > 0;

    return (
        <PortalLayout
            isForm
            title={tour.title}
            back={{ href: '/departures', label: 'departures' }}
            badges={
                <>
                    <DepartureStatusBadge status={status} />
                    {departure.is_private && (
                        <Badge variant="outline">{isRide ? 'Private van' : boat ? 'Whole boat' : 'Private'}</Badge>
                    )}
                </>
            }
            actions={
                <>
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
            {status !== 'draft' && (
                <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 rounded-lg border bg-card px-4 py-3 sm:px-6">
                    <SeatsLeft seats={seats} departure={departure} />
                    <div className="flex flex-wrap gap-2">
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
            {status === 'draft' && <DepartureForm packages={packages} today={today} departure={departure} />}
            <ChangeList title={status === 'draft' ? 'On the day' : isRide ? 'This ride' : 'This trip'}>
                {status !== 'draft' && (
                    <When departure={departure} boat={boat} today={today} canMove={canMoveGroup} canChange={isOpen} />
                )}
                {boat && !isRide && <ChangeRow title="Boat" value={`${boat}, only for this group`} />}
                {group && <GroupRows group={group} />}
                {status !== 'draft' && !boat && (
                    <ChangeRow
                        title="Guests"
                        action={isOpen ? 'Change' : null}
                        value={
                            <>
                                {departure.min_pax} to {departure.capacity}
                                {departure.own_price_centavos !== null &&
                                    `, ${formatPesos(departure.own_price_centavos)} each on this date`}
                                <p className="text-sm font-normal text-muted-foreground">
                                    With fewer than {departure.min_pax}, decide by {formatDay(departure.decision_on)}{' '}
                                    whether it runs.
                                </p>
                            </>
                        }
                    >
                        {(close) => (
                            <DepartureForm packages={packages} today={today} departure={departure} onClose={close} />
                        )}
                    </ChangeRow>
                )}
                {isRide && boat && (
                    <RideVan id={departure.id} van={boat} others={other_vans} canChange={canMoveGroup} />
                )}
                <DepartureStaff id={departure.id} staff={staff} canChange={canChange} />
                {!isRide && (
                    <>
                        <DepartureVehicles id={departure.id} vehicles={vehicles} guests={taken} canChange={canChange} />
                        {(canChange || group_chat_url) && (
                            <DepartureGroupChat id={departure.id} link={group_chat_url} canChange={canChange} />
                        )}
                    </>
                )}
                {departure.departure_schedule_id && (
                    <ChangeRow
                        title="Made by"
                        value="A schedule that adds dates by itself"
                        link={{ href: `/schedules/${departure.departure_schedule_id}/edit`, label: 'See the schedule' }}
                    />
                )}
            </ChangeList>
        </PortalLayout>
    );
}

interface WhenProps {
    departure: Departure;
    boat: string | null;
    today: string;
    /** A group with a boat or van to itself is still coming, so its trip can move. */
    canMove: boolean;
    canChange: boolean;
}

function When({ departure, boat, today, canMove, canChange }: WhenProps) {
    if (departure.busy_from !== null) {
        return <RideTime departure={departure} today={today} canChange={canMove} />;
    }

    return (
        <ChangeRow
            title="Day and time"
            action={boat && canMove ? 'Change' : null}
            value={
                <>
                    {formatDay(departure.departs_on)}, {formatTime(departure.departure_time)}{' '}
                    <span className="font-normal text-muted-foreground">{zoneName(departure.time_zone)}</span>
                    {!boat && canChange && (
                        <p className="text-sm font-normal text-muted-foreground">
                            This can't change once a trip is scheduled. To run it on another date, move its guests
                            there.
                        </p>
                    )}
                </>
            }
        >
            {boat ? (close) => <BoatDay id={departure.id} boat={boat} today={today} onClose={close} /> : undefined}
        </ChangeRow>
    );
}

/** Who has the boat or van to themselves, and where a van takes them. */
function GroupRows({ group }: { group: Group }) {
    const stops = rideStops(group.ride);

    return (
        <>
            <ChangeRow
                title="Booked by"
                link={{ href: `/bookings/${group.booking_id}`, label: 'See the booking' }}
                value={
                    <>
                        {group.name}, {plural(group.guests, 'guest')}
                        {group.is_held && <span className="font-normal"> (on hold)</span>}
                        {group.contact_number && (
                            <p className="text-sm font-normal text-muted-foreground">{group.contact_number}</p>
                        )}
                    </>
                }
            />
            {stops.map(([label, text]) => (
                <ChangeRow key={label} title={label} value={text} />
            ))}
        </>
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
