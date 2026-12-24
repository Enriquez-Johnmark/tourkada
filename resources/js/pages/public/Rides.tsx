import { Link } from '@inertiajs/react';
import { GuidePrice } from '@/components/guide-price';
import { SitePage } from '@/components/site-page';
import { TourPicture } from '@/components/tour-picture';
import { formatMinutes, formatPrice, plural } from '@/lib/format';
import type { PackagePhoto, Ride } from '@/types';

export default function Rides({ rides }: { rides: (Ride & { photo: PackagePhoto | null })[] }) {
    return (
        <SitePage title="Your own van and driver" intro="Choose a ride, a day and a time. One price for the whole van.">
            <div className="mx-auto max-w-7xl px-5 pt-10 sm:px-8">
                {rides.length > 0 ? (
                    <ul className="divide-y border-y">
                        {rides.map((ride) => (
                            <li
                                key={ride.slug}
                                className="group relative grid grid-cols-[5.5rem_minmax(0,1fr)] items-center gap-x-5 gap-y-2 py-5 sm:grid-cols-[11rem_minmax(0,1fr)_auto] sm:gap-x-8"
                            >
                                <TourPicture
                                    photo={ride.photo}
                                    title={ride.title}
                                    sizes="(min-width: 640px) 11rem, 6rem"
                                    className="aspect-square rounded-2xl sm:aspect-[3/2]"
                                />
                                <div className="grid gap-1">
                                    <h2 className="text-xl leading-tight font-bold tracking-[-0.02em] text-balance sm:text-2xl">
                                        <Link
                                            href={`/vans/${ride.slug}`}
                                            className="outline-none after:absolute after:inset-0 after:rounded-2xl group-hover:underline group-hover:underline-offset-4 focus-visible:after:ring-[3px] focus-visible:after:ring-ring"
                                        >
                                            {ride.title}
                                        </Link>
                                    </h2>
                                    <p>
                                        {ride.goes_to && 'About '}
                                        {formatMinutes(ride.minutes)}, up to {plural(ride.most, 'guest')}
                                    </p>
                                </div>
                                <p className="col-start-2 sm:col-start-3 sm:text-right">
                                    <span className="text-xl font-bold tabular-nums">
                                        {formatPrice(ride.price_centavos)}
                                    </span>{' '}
                                    <span className="sm:block">for the whole van</span>{' '}
                                    <GuidePrice centavos={ride.price_centavos} />
                                </p>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="text-lg">No ride is open for booking right now. Contact us and we'll help.</p>
                )}
            </div>
        </SitePage>
    );
}
