import { useForm } from '@inertiajs/react';
import { ChangeButtons, ChangeRow, Empty } from '@/components/change-list';
import { CheckChoice, ChoiceList } from '@/components/choice';
import { OtherTrips, type OtherTrip } from '@/components/other-trips';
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

export function DepartureVehicles({ id, vehicles, guests, canChange }: Props & { canChange: boolean }) {
    const assigned = vehicles.filter((item) => item.is_assigned);
    const short = shortagesOf(assigned, guests);

    return vehicles.length === 0 ? (
        <ChangeRow
            title="Vans and boats"
            value={<Empty>You haven't added any yet</Empty>}
            link={canChange ? { href: '/vehicles', label: 'Add your vans and boats' } : undefined}
        />
    ) : (
        <ChangeRow
            title="Vans and boats"
            action={canChange ? (assigned.length > 0 ? 'Change' : 'Choose') : null}
            value={
                <>
                    {assigned.map(({ name }) => name).join(', ') || <Empty>None yet</Empty>}
                    <Shortages short={short} guests={guests} />
                </>
            }
        >
            {(close) => <VehiclesForm id={id} vehicles={vehicles} guests={guests} onClose={close} />}
        </ChangeRow>
    );
}

/** The same guests ride to the pier and then sail, so each kind needs a seat for everyone. */
function shortagesOf(chosen: VehicleChoice[], guests: number): Shortage[] {
    return (['road', 'boat'] as const)
        .map((kind) => ({ kind, items: chosen.filter((item) => item.kind === kind) }))
        .filter(({ items }) => items.length > 0)
        .map(({ kind, items }) => ({ kind, seats: items.reduce((sum, item) => sum + item.seats, 0) }))
        .filter(({ seats }) => seats < guests);
}

function Shortages({ short, guests }: { short: Shortage[]; guests: number }) {
    return short.map((shortage) => (
        <p key={shortage.kind} className="text-sm font-medium text-destructive">
            {shortageText(shortage, guests)}
        </p>
    ));
}

function VehiclesForm({ id, vehicles, guests, onClose }: Props & { onClose: () => void }) {
    const form = useForm({
        vehicle_ids: vehicles.filter((item) => item.is_assigned && !item.is_retired).map((item) => item.id),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const chosen = vehicles.filter((item) => data.vehicle_ids.includes(item.id));

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/vehicles`, { preserveScroll: true, onSuccess: onClose });
            }}
        >
            <ChoiceList title="What carries these guests?" error={errors.vehicle_ids}>
                {vehicles.map((item) => {
                    const isChosen = data.vehicle_ids.includes(item.id);

                    return (
                        <div key={item.id} className="grid gap-1">
                            <CheckChoice
                                title={item.name}
                                detail={`${kindNames[item.kind]}, ${plural(item.seats, 'seat')}`}
                                checked={isChosen}
                                disabled={item.is_retired}
                                onChange={(checked) =>
                                    setData(
                                        'vehicle_ids',
                                        checked
                                            ? [...data.vehicle_ids, item.id]
                                            : data.vehicle_ids.filter((other) => other !== item.id),
                                    )
                                }
                            >
                                {item.is_retired && 'Out of use since it was chosen. Save to remove it.'}
                            </CheckChoice>
                            {isChosen && <OtherTrips trips={item.other_trips} start="Also needed for" />}
                        </div>
                    );
                })}
            </ChoiceList>
            <div role="status" className="grid gap-1 empty:hidden">
                <Shortages short={shortagesOf(chosen, guests)} guests={guests} />
            </div>
            <ChangeButtons label="Save vans and boats" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
