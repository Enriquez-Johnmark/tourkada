import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import { GuidePrice } from '@/components/guide-price';
import { TourPicture } from '@/components/tour-picture';
import { formatPrice, plural } from '@/lib/format';
import type { BoatCard, BoatPrice } from '@/types';

interface Props {
    boats: BoatCard[];
    /** The trip that someone reads about, which the boat's page then starts with. */
    trip?: string;
    heading: 'h2' | 'h3';
}

/** What the price covers, such as "for up to 2 guests, then ₱5,000 for each extra guest". */
export function boatPriceText({ included_guests, extra_guest_centavos, most }: BoatPrice): string {
    const covered = `for up to ${plural(included_guests, 'guest')}`;

    if (included_guests >= most) {
        return covered;
    }

    return `${covered}, then ${extra_guest_centavos === 0 ? 'nothing' : formatPrice(extra_guest_centavos)} for each extra guest`;
}

export function BoatList({ boats, trip, heading: Heading }: Props) {
    // One boat alone would fill the screen with its photo...
    const isAlone = boats.length === 1;

    return (
        <ul className={cn('grid gap-x-6 gap-y-12', !isAlone && 'sm:grid-cols-2')}>
            {boats.map((boat) => (
                <li
                    key={boat.slug}
                    className={cn(
                        'group relative grid content-start gap-x-8 gap-y-4',
                        isAlone && 'sm:grid-cols-2 sm:items-center',
                    )}
                >
                    <TourPicture
                        photo={boat.photo}
                        title={boat.name}
                        sizes="(min-width: 1024px) 40rem, 92vw"
                        className="aspect-[3/2] rounded-3xl *:transition-transform *:duration-700 *:ease-out group-hover:*:scale-[1.03]"
                    />
                    <div className="grid gap-1.5">
                        <Heading className="text-2xl font-bold leading-tight tracking-[-0.02em]">
                            <Link
                                href={`/boats/${boat.slug}${trip ? `?trip=${trip}` : ''}`}
                                className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring focus-visible:after:ring-offset-4"
                            >
                                {boat.name}
                            </Link>
                        </Heading>
                        <p>
                            Carries {plural(boat.guests, 'guest')}
                            {boat.overnight_guests !== null && `, and ${boat.overnight_guests} can sleep on board`}
                        </p>
                        <p>
                            {!trip && boat.trips.length > 1 && 'From '}
                            <span className="text-lg font-bold">{formatPrice(boat.price.price_centavos)}</span>{' '}
                            {boatPriceText(boat.price)} <GuidePrice centavos={boat.price.price_centavos} />
                        </p>
                        {!trip && <p className="text-muted-foreground">{boat.trips.join(', ')}</p>}
                    </div>
                </li>
            ))}
        </ul>
    );
}
