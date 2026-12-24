import { Link } from '@inertiajs/react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatPesos } from '@/lib/format';

interface RideRow {
    id: number;
    title: string;
    price_centavos: number;
    is_offered: boolean;
    /** The names of those that can do it now. */
    vans: string[];
}

export default function Index({ rides }: { rides: RideRow[] }) {
    return (
        <PortalLayout
            title="Private vans"
            actions={
                <>
                    {rides.length > 0 && (
                        <Button variant="outline" asChild>
                            <Link href="/ride-bookings/create">Book for a caller</Link>
                        </Button>
                    )}
                    <Button asChild>
                        <Link href="/rides/create">Add a ride</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose text-muted-foreground">
                Guests book a whole van with its driver, for one price. We pick a free van, and never give one to two
                groups at once. Booked rides are under{' '}
                <Link href="/departures" className="text-foreground underline underline-offset-4">
                    Departures
                </Link>
                , and you close days for repairs under{' '}
                <Link href="/vehicles" className="text-foreground underline underline-offset-4">
                    Vans and boats
                </Link>
                .
            </p>
            {rides.length === 0 ? (
                <p>No rides yet. Add the first one, such as from the airport to your town.</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {rides.map(({ id, title, price_centavos, is_offered, vans }) => (
                        <li key={id} className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3">
                            <div className="min-w-0">
                                <p className="flex flex-wrap items-center gap-2 break-words">
                                    <Link
                                        href={`/rides/${id}/edit`}
                                        className="font-medium underline-offset-4 hover:underline"
                                    >
                                        {title}
                                    </Link>
                                    <Badge variant={is_offered && vans.length > 0 ? 'default' : 'secondary'}>
                                        {is_offered && vans.length > 0 ? 'On your site' : 'Not on your site'}
                                    </Badge>
                                </p>
                                <p className="text-sm text-muted-foreground">
                                    {vans.length > 0 ? vans.join(', ') : 'No van can do this ride. Choose one.'}
                                </p>
                            </div>
                            <p className="tabular-nums">{formatPesos(price_centavos)}</p>
                        </li>
                    ))}
                </ul>
            )}
        </PortalLayout>
    );
}
