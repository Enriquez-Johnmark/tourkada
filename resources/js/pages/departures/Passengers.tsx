import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { countryName, formatDay, formatTime, plural } from '@/lib/format';

interface Passenger {
    id: number;
    name: string | null;
    /** On the day of the trip. */
    age: number | null;
    /** The adult a child travels with. */
    companion: string | null;
    nationality: string | null;
    address: string | null;
}

interface Props {
    company: string;
    passengers: Passenger[];
    trip: {
        id: number;
        title: string;
        departs_on: string;
        departure_time: string;
        time_zone: string;
        meeting_point: string | null;
        boats: string[];
        staff: string[];
    };
}

const columns = ['Name', 'Child’s companion', 'Sex', 'Age', 'Nationality', 'Address'];

export default function Passengers({ company, passengers, trip }: Props) {
    const babies = passengers.filter((passenger) => passenger.age === 0).length;
    const missing = passengers.filter(
        ({ name, age, address }) => name === null || age === null || address === null,
    ).length;

    return (
        <PortalLayout
            title="Passenger list"
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href={`/departures/${trip.id}/check-in`}>Back to check-in</Link>
                    </Button>
                    {passengers.length > 0 && (
                        <Button type="button" onClick={() => window.print()}>
                            Print
                        </Button>
                    )}
                </>
            }
        >
            <div className="grid gap-2 print:hidden">
                <p className="max-w-prose text-muted-foreground">
                    For the Coast Guard, before the boat leaves. Write the sex of each guest, the captain and the crew
                    by hand, and let the captain sign it.
                </p>
                {missing > 0 && (
                    <p className="max-w-prose text-sm">
                        <strong className="font-medium">{plural(missing, 'guest')}</strong> still{' '}
                        {missing === 1 ? 'needs' : 'need'} a name, a birthday or an address.
                    </p>
                )}
            </div>
            <dl className="grid gap-x-8 gap-y-2 text-sm sm:grid-cols-2 print:grid-cols-2">
                <Line label="Operator">{company}</Line>
                <Line label="Boat">{trip.boats.join(', ')}</Line>
                <Line label="Trip">{trip.title}</Line>
                <Line label="Leaves from">{trip.meeting_point}</Line>
                <Line label="Leaves on">
                    {formatDay(trip.departs_on)}, {formatTime(trip.departure_time, trip.time_zone)}
                </Line>
                <Line label="Passengers">
                    {passengers.length - babies}
                    {babies > 0 && `, and ${plural(babies, 'child', 'children')} under 1 year`}
                </Line>
            </dl>
            {passengers.length === 0 ? (
                <p className="text-muted-foreground">No guests are confirmed yet.</p>
            ) : (
                <div
                    className="overflow-x-auto print:overflow-visible"
                    tabIndex={0}
                    role="region"
                    aria-label="Passengers"
                >
                    <table className="w-full border-collapse text-sm print:text-xs">
                        <thead>
                            <tr>
                                <th scope="col" className="border px-2 py-1.5 text-left font-medium">
                                    <span className="sr-only">Number</span>
                                </th>
                                {columns.map((column) => (
                                    <th key={column} scope="col" className="border px-2 py-1.5 text-left font-medium">
                                        {column}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {passengers.map((passenger, index) => (
                                <tr key={passenger.id} className="break-inside-avoid align-top">
                                    <td className="border px-2 py-1.5 tabular-nums">{index + 1}</td>
                                    <td className="min-w-36 border px-2 py-1.5 font-medium">{passenger.name}</td>
                                    <td className="border px-2 py-1.5">{passenger.companion}</td>
                                    <td className="min-w-12 border" />
                                    <td className="border px-2 py-1.5 tabular-nums">
                                        {passenger.age === 0 ? 'Under 1' : passenger.age}
                                    </td>
                                    <td className="border px-2 py-1.5">
                                        {passenger.nationality && countryName(passenger.nationality)}
                                    </td>
                                    <td className="min-w-48 border px-2 py-1.5">{passenger.address}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
            <dl className="hidden gap-6 text-sm print:grid print:break-inside-avoid">
                <Line label="Guide">{trip.staff.join(', ')}</Line>
                <Line label="Captain" />
                <Line label="Crew" />
                <Line label="Signature of the captain" />
            </dl>
        </PortalLayout>
    );
}

/** What is empty gets a line to write on. */
function Line({ label, children }: { label: string; children?: ReactNode }) {
    return (
        <div className="flex gap-3">
            <dt className="shrink-0 text-muted-foreground print:text-foreground">{label}</dt>
            <dd className="min-h-5 flex-1 font-medium print:border-b">
                {children || <span className="sr-only">Not known yet</span>}
            </dd>
        </div>
    );
}
