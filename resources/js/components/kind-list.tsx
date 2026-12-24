import { Link } from '@inertiajs/react';
import { TourPicture } from '@/components/tour-picture';
import { toQuery, type TripFilter } from '@/components/trip-filters';
import { plural } from '@/lib/format';
import type { PackagePhoto } from '@/types';

export interface Kind {
    name: string;
    trips: number;
    photo: PackagePhoto | null;
}

/** Kinds of trips, each with a photo of one of them. Pressing one narrows the list of trips on the first page. */
export function KindList({ kinds, filters }: { kinds: Kind[]; filters: TripFilter }) {
    return (
        <ul className="grid gap-x-6 gap-y-5 sm:grid-cols-2 lg:grid-cols-4 lg:gap-y-8">
            {kinds.map(({ name, trips, photo }) => (
                <li key={name} className="group relative flex items-center gap-4">
                    <TourPicture
                        photo={photo}
                        title={name}
                        sizes="7rem"
                        className="size-24 shrink-0 rounded-3xl *:transition-transform *:duration-700 *:ease-out group-hover:*:scale-[1.04] sm:size-28"
                    />
                    <div className="min-w-0">
                        <h3 className="text-xl font-bold tracking-tight break-words">
                            <Link
                                href="/#tours"
                                data={toQuery({ ...filters, country: null, place: null, length: null, kind: name })}
                                className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring focus-visible:after:ring-offset-4"
                            >
                                {name}
                            </Link>
                        </h3>
                        <p className="text-muted-foreground">{plural(trips, 'trip')}</p>
                    </div>
                </li>
            ))}
        </ul>
    );
}
