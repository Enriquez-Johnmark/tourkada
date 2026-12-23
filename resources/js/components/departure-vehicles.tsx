import { Link, useForm } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { OtherTrips, type OtherTrip } from '@/components/other-trips';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { kindNames } from '@/components/vehicle-fields';
import { plural } from '@/lib/format';
import type { VehicleKind } from '@/types';

export interface VehicleChoice {
    id: number;
    name: string;
    kind: VehicleKind;
    seats: number;
    is_assigned: boolean;
    is_retired: boolean;
    other_trips: OtherTrip[];
}

export interface Shortage {
    kind: VehicleKind;
    seats: number;
}

/** What is too small, such as "The boats have 8 seats for 10 guests." */
export function shortageText({ kind, seats }: Shortage, guests: number): string {
    return `The ${kind === 'boat' ? 'boats have' : 'vans have'} ${plural(seats, 'seat')} for ${plural(guests, 'guest')}.`;
}

interface Props {
    id: number;
    vehicles: VehicleChoice[];
    /** Confirmed and held. */
    guests: number;
}

export function DepartureVehicles({ id, vehicles, guests }: Props) {
    const form = useForm({
        vehicle_ids: vehicles.filter((item) => item.is_assigned && !item.is_retired).map((item) => item.id),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const chosen = vehicles.filter((item) => data.vehicle_ids.includes(item.id));
    // The same guests ride to the pier and then sail, so each kind needs a seat for everyone...
    const short = (['road', 'boat'] as const)
        .map((kind) => ({ kind, items: chosen.filter((item) => item.kind === kind) }))
        .filter(({ items }) => items.length > 0)
        .map(({ kind, items }) => ({ kind, seats: items.reduce((sum, item) => sum + item.seats, 0) }))
        .filter(({ seats }) => seats < guests);

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/vehicles`, { preserveScroll: true });
            }}
        >
            <Section title="Vans and boats">
                {vehicles.length === 0 ? (
                    <p>
                        <Link href="/vehicles" className="underline underline-offset-4">
                            Add your vans and boats
                        </Link>{' '}
                        to choose what carries these guests.
                    </p>
                ) : (
                    <>
                        <fieldset>
                            <legend className="mb-1 text-sm text-muted-foreground">What carries these guests?</legend>
                            <ul className="grid">
                                {vehicles.map((item) => {
                                    const isChosen = data.vehicle_ids.includes(item.id);

                                    return (
                                        <li key={item.id}>
                                            <Label className="min-h-11 gap-3 font-normal">
                                                <Checkbox
                                                    checked={isChosen}
                                                    disabled={item.is_retired}
                                                    aria-describedby={`vehicle-${item.id}`}
                                                    onCheckedChange={(checked) =>
                                                        setData(
                                                            'vehicle_ids',
                                                            checked === true
                                                                ? [...data.vehicle_ids, item.id]
                                                                : data.vehicle_ids.filter((other) => other !== item.id),
                                                        )
                                                    }
                                                />
                                                <span className="font-medium">{item.name}</span>
                                                <span className="text-muted-foreground">
                                                    {kindNames[item.kind]}, {plural(item.seats, 'seat')}
                                                </span>
                                            </Label>
                                            <div id={`vehicle-${item.id}`} className="ml-7 grid gap-1 text-sm">
                                                {item.is_retired && (
                                                    <p className="pb-2 text-destructive">
                                                        Out of use since it was chosen. Save to remove it.
                                                    </p>
                                                )}
                                                {isChosen && (
                                                    <OtherTrips trips={item.other_trips} start="Also needed for" />
                                                )}
                                            </div>
                                        </li>
                                    );
                                })}
                            </ul>
                        </fieldset>
                        <div role="status" className="grid gap-1 empty:hidden">
                            {short.map((shortage) => (
                                <p key={shortage.kind} className="font-medium text-destructive">
                                    {shortageText(shortage, guests)}
                                </p>
                            ))}
                        </div>
                        <FieldError message={errors.vehicle_ids} />
                        <div>
                            <Button type="submit" variant="outline" disabled={form.processing}>
                                Save vans and boats
                            </Button>
                        </div>
                    </>
                )}
            </Section>
        </form>
    );
}
