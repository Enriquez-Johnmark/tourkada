import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import { TourPicture } from '@/components/tour-picture';
import { plural } from '@/lib/format';
import type { PackagePhoto } from '@/types';

/** A place, or a whole country. */
export interface Place {
    name: string;
    href: string;
    trips: number;
    photo: PackagePhoto | null;
}

/** Places the company goes to, each with a photo of one of its trips. */
export function PlaceList({ places, headingAs: Heading = 'h3' }: { places: Place[]; headingAs?: 'h2' | 'h3' }) {
    return (
        <ul
            className={cn(
                'grid grid-cols-2 gap-x-4 gap-y-8 sm:gap-x-6',
                places.length !== 2 && 'md:grid-cols-3',
                places.length > 3 && 'lg:grid-cols-4',
            )}
        >
            {places.map((place) => (
                <li key={place.href} data-slot="place" className="group relative grid content-start gap-3">
                    <TourPicture
                        photo={place.photo}
                        title={place.name}
                        sizes={
                            places.length === 2
                                ? '(min-width: 1280px) 38rem, 48vw'
                                : '(min-width: 1280px) 25rem, (min-width: 768px) 32vw, 46vw'
                        }
                        className="aspect-square rounded-3xl md:aspect-[4/3] *:transition-transform *:duration-700 *:ease-out group-hover:*:scale-[1.04]"
                    />
                    <div data-slot="place-words" className="min-w-0">
                        <Heading className="font-place text-xl font-bold tracking-[-0.02em] break-words sm:text-2xl">
                            <Link
                                href={place.href}
                                className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring focus-visible:after:ring-offset-4"
                            >
                                {place.name}
                            </Link>
                        </Heading>
                        <p className="text-muted-foreground">{plural(place.trips, 'trip')}</p>
                    </div>
                </li>
            ))}
        </ul>
    );
}
