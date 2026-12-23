import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Notice } from '@/components/notice';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDays, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';

interface Room {
    id: number;
    name: string;
    sleeps: number;
}

interface RoomGuest {
    id: number;
    name: string | null;
    /** Its reference. */
    booking: string;
    is_held: boolean;
    room_id: number | null;
}

interface Props {
    departure: { id: number; title: string; departs_on: string; last_day: string };
    rooms: Room[];
    guests: RoomGuest[];
    nights: number;
    can_change: boolean;
}

export default function Rooms({ departure, rooms, guests, nights, can_change }: Props) {
    const path = `/departures/${departure.id}`;

    return (
        <PortalLayout
            title="Rooms"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={`${path}/edit`}>Back to departure</Link>
                    </Button>
                    {guests.length > 0 && rooms.length > 0 && (
                        <Button variant="outline" asChild>
                            <a href={`${path}/rooms/export`} download>
                                Export for the hotel
                            </a>
                        </Button>
                    )}
                </>
            }
        >
            <div>
                <p className="font-semibold">{departure.title}</p>
                <p className="text-sm text-muted-foreground">
                    {formatDays(departure.departs_on, departure.last_day)}, {plural(nights, 'night')}
                </p>
            </div>
            {nights === 0 && (
                <Notice>
                    This trip is over on the day it starts, so nobody needs a room. The itinerary of its package says
                    how many days it takes.
                </Notice>
            )}
            {!can_change && <Notice>This trip is over or called off, so its rooms can't change.</Notice>}
            {guests.length === 0 ? (
                <p className="text-muted-foreground">Nobody has a seat on this departure yet.</p>
            ) : (
                rooms.length > 0 && (
                    <WhoSleepsWhere
                        // Its choices start again when a room comes or goes...
                        key={rooms.map((room) => room.id).join()}
                        path={path}
                        rooms={rooms}
                        guests={guests}
                        canChange={can_change}
                    />
                )
            )}
            {can_change && <NewRooms path={path} />}
        </PortalLayout>
    );
}

interface ListProps {
    path: string;
    rooms: Room[];
    guests: RoomGuest[];
    canChange: boolean;
}

/** Guests without a name are only counted, because a large group often names nobody until the last week. */
function namesOf(guests: RoomGuest[]): string {
    const names = guests.map((guest) => guest.name).filter((name) => name !== null);
    const nameless = guests.length - names.length;

    return [...names, nameless > 0 && `${plural(nameless, 'guest')} without a name yet`].filter(Boolean).join(', ');
}

function WhoSleepsWhere({ path, rooms, guests, canChange }: ListProps) {
    const form = useForm({ guests: guests.map(({ id, room_id }) => ({ guest_id: id, room_id })) });
    const errors = form.errors as Record<string, string | undefined>;
    const roomOf = (guest: RoomGuest) => form.data.guests.find((place) => place.guest_id === guest.id)?.room_id ?? null;
    const move = (guest: RoomGuest, room_id: number | null) =>
        form.setData(
            'guests',
            form.data.guests.map((place) => (place.guest_id === guest.id ? { ...place, room_id } : place)),
        );
    const without = guests.filter((guest) => roomOf(guest) === null);

    return (
        <>
            <section aria-labelledby="rooms" className="grid gap-3">
                <h2 id="rooms" className="font-semibold">
                    {plural(rooms.length, 'room')}
                </h2>
                <ul className="divide-y rounded-lg border bg-card">
                    {rooms.map(({ id, name, sleeps }) => {
                        const sleeping = guests.filter((guest) => roomOf(guest) === id);

                        return (
                            <li
                                key={id}
                                className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3"
                            >
                                <div className="min-w-0">
                                    <p className="font-medium break-words">
                                        {name}{' '}
                                        <span className="font-normal text-muted-foreground tabular-nums">
                                            {sleeping.length} of {sleeps}
                                        </span>
                                    </p>
                                    <p className="text-sm break-words">{namesOf(sleeping) || 'Empty'}</p>
                                    {sleeping.length > sleeps && (
                                        <p role="status" className="text-sm font-medium text-destructive">
                                            Too many for this room.
                                        </p>
                                    )}
                                </div>
                                {canChange && (
                                    <ConfirmButton
                                        label="Remove"
                                        title={`Remove ${name}?`}
                                        description={
                                            sleeping.length > 0
                                                ? 'Its guests are without a room again.'
                                                : 'Nobody sleeps there.'
                                        }
                                        href={`${path}/rooms/${id}`}
                                        method="delete"
                                    />
                                )}
                            </li>
                        );
                    })}
                </ul>
                <p role="status" className={without.length > 0 ? 'max-w-prose font-medium' : ''}>
                    {without.length === 0 ? 'Every guest has a room.' : `Without a room: ${namesOf(without)}.`}
                </p>
            </section>
            {canChange && (
                <form
                    className="grid gap-3"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`${path}/room-guests`, { preserveScroll: true });
                    }}
                >
                    <h2 className="font-semibold">Who sleeps where</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {guests.map((guest) => (
                            <li
                                key={guest.id}
                                className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2"
                            >
                                <label htmlFor={`guest-${guest.id}`} className="min-w-0">
                                    <span className="block font-medium break-words">{guest.name ?? 'No name yet'}</span>
                                    <span className="text-sm text-muted-foreground tabular-nums">
                                        {guest.booking}
                                        {guest.is_held && ', held'}
                                    </span>
                                </label>
                                <select
                                    id={`guest-${guest.id}`}
                                    className="h-10 w-full rounded-md border border-input bg-transparent px-3 text-sm shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 sm:w-56"
                                    value={roomOf(guest) ?? ''}
                                    onChange={(event) =>
                                        move(guest, event.target.value ? Number(event.target.value) : null)
                                    }
                                >
                                    <option value="">No room</option>
                                    {rooms.map((room) => (
                                        <option key={room.id} value={room.id}>
                                            {room.name}
                                        </option>
                                    ))}
                                </select>
                            </li>
                        ))}
                    </ul>
                    <FieldError message={errors.guests ?? errors.status} />
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Save rooms
                        </Button>
                    </div>
                </form>
            )}
        </>
    );
}

function NewRooms({ path }: { path: string }) {
    const form = useForm({ name: '', sleeps: '2', count: '1' });
    const errors = form.errors as Record<string, string | undefined>;
    const bind = (name: 'name' | 'sleeps' | 'count') => ({
        id: name,
        required: true,
        value: form.data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => form.setData(name, event.target.value),
    });

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`${path}/rooms`, {
                    preserveScroll: true,
                    onError: focusFirstError,
                    onSuccess: () => form.reset(),
                });
            }}
        >
            <Section title="Add rooms">
                <Field
                    id="name"
                    label="Name"
                    hint="Such as Twin or Family room. When you add several, each gets a number."
                    error={errors.name}
                >
                    <Input {...bind('name')} maxLength={60} className="sm:max-w-80" />
                </Field>
                <div className="grid grid-cols-2 gap-4 sm:max-w-80">
                    <Field id="sleeps" label="Sleeps" error={errors.sleeps}>
                        <Input {...bind('sleeps')} type="number" min={1} max={20} />
                    </Field>
                    <Field id="count" label="How many rooms" error={errors.count}>
                        <Input {...bind('count')} type="number" min={1} max={50} />
                    </Field>
                </div>
                <FieldError message={errors.status} />
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Add
                    </Button>
                </div>
            </Section>
        </form>
    );
}
