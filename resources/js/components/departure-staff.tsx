import { Link, useForm } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { formatDay, formatTime, roleNames } from '@/lib/format';
import type { Role } from '@/types';

export interface StaffChoice {
    id: number;
    name: string;
    role: Role;
    is_assigned: boolean;
    is_suspended: boolean;
    other_trips: { id: number; title: string; departs_on: string; departure_time: string }[];
}

export function DepartureStaff({ id, staff }: { id: number; staff: StaffChoice[] }) {
    const form = useForm({
        user_ids: staff.filter((person) => person.is_assigned && !person.is_suspended).map((person) => person.id),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/staff`, { preserveScroll: true });
            }}
        >
            <Section title="Staff">
                <fieldset>
                    <legend className="mb-1 text-sm text-muted-foreground">Who runs this departure?</legend>
                    <ul className="grid">
                        {staff.map((person) => {
                            const isChosen = data.user_ids.includes(person.id);

                            return (
                                <li key={person.id}>
                                    <Label className="min-h-11 gap-3 font-normal">
                                        <Checkbox
                                            checked={isChosen}
                                            disabled={person.is_suspended}
                                            aria-describedby={`staff-${person.id}`}
                                            onCheckedChange={(checked) =>
                                                setData(
                                                    'user_ids',
                                                    checked === true
                                                        ? [...data.user_ids, person.id]
                                                        : data.user_ids.filter((chosen) => chosen !== person.id),
                                                )
                                            }
                                        />
                                        <span className="font-medium">{person.name}</span>
                                        <span className="text-muted-foreground">{roleNames[person.role]}</span>
                                    </Label>
                                    <div id={`staff-${person.id}`} className="ml-7 grid gap-1 text-sm">
                                        {person.is_suspended && (
                                            <p className="pb-2 text-destructive">
                                                Suspended after being chosen. Save to remove them.
                                            </p>
                                        )}
                                        {isChosen &&
                                            person.other_trips.map((trip) => (
                                                <p key={trip.id} className="pb-2">
                                                    Also runs{' '}
                                                    <Link
                                                        href={`/departures/${trip.id}/edit`}
                                                        className="underline underline-offset-4"
                                                    >
                                                        {trip.title}
                                                    </Link>
                                                    , which leaves {formatDay(trip.departs_on)},{' '}
                                                    {formatTime(trip.departure_time)}.
                                                </p>
                                            ))}
                                    </div>
                                </li>
                            );
                        })}
                    </ul>
                </fieldset>
                <FieldError message={errors.user_ids} />
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save staff
                    </Button>
                </div>
            </Section>
        </form>
    );
}
