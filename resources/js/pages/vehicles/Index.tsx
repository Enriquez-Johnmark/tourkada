import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Section } from '@/components/form-section';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { kindNames, type VehicleData, VehicleFields } from '@/components/vehicle-fields';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Vehicle } from '@/types';

interface Props {
    vehicles: Vehicle[];
    rents_boats: boolean;
    rents_vans: boolean;
}

export default function Index({ vehicles, rents_boats, rents_vans }: Props) {
    const inUse = vehicles.filter((vehicle) => vehicle.retired_at === null);
    const retired = vehicles.filter((vehicle) => vehicle.retired_at !== null);
    const form = useForm<VehicleData>({ name: '', kind: 'road', seats: '' });

    return (
        <PortalLayout
            title="Vans and boats"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/departures">Back to departures</Link>
                </Button>
            }
        >
            <p className="max-w-prose text-muted-foreground">
                What carries your guests. Choose them on each departure, and we warn you when one is needed twice or has
                too few seats.
            </p>

            {[...inUse, ...retired].length > 0 && (
                <ul className="divide-y rounded-lg border bg-card">
                    {[...inUse, ...retired].map(({ id, name, kind, seats, retired_at, is_offered }) => (
                        <li key={id} className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3">
                            <div className="min-w-0">
                                <p className="flex flex-wrap items-center gap-2 font-medium break-words">
                                    {name}
                                    {retired_at && <Badge variant="secondary">Out of use</Badge>}
                                    {rents_boats && is_offered && !retired_at && (
                                        <Badge variant="outline">On your site</Badge>
                                    )}
                                </p>
                                <p className="text-sm text-muted-foreground">
                                    {kindNames[kind]}, {plural(seats, 'seat')}
                                </p>
                            </div>
                            <div className="flex flex-wrap gap-2">
                                {rents_boats && kind === 'boat' && (
                                    <Button variant="outline" asChild>
                                        <Link href={`/vehicles/${id}/offer`} aria-label={`Whole boat ${name}`}>
                                            Whole boat
                                        </Link>
                                    </Button>
                                )}
                                {(kind === 'boat' ? rents_boats : rents_vans) && (
                                    <Button variant="outline" asChild>
                                        <Link href={`/vehicles/${id}/days`} aria-label={`Days of ${name}`}>
                                            Days
                                        </Link>
                                    </Button>
                                )}
                                <Button variant="outline" asChild>
                                    <Link href={`/vehicles/${id}/edit`} aria-label={`Edit ${name}`}>
                                        Edit
                                    </Link>
                                </Button>
                                {retired_at ? (
                                    <ConfirmButton
                                        label="Use again"
                                        title={`Use ${name} again?`}
                                        description="You can choose it on departures again."
                                        href={`/vehicles/${id}/retirement`}
                                        method="delete"
                                    />
                                ) : (
                                    <ConfirmButton
                                        label="Take out of use"
                                        title={`Take ${name} out of use?`}
                                        description="Nobody can choose it for a departure any more. Departures that have it keep it until you change them."
                                        href={`/vehicles/${id}/retirement`}
                                    />
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}

            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/vehicles', {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => form.reset(),
                    });
                }}
            >
                <Section title="Add a van or boat">
                    <VehicleFields
                        data={form.data}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                        errors={form.errors}
                    />
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Add
                        </Button>
                    </div>
                </Section>
            </form>
        </PortalLayout>
    );
}
