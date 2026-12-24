import { Check, Clock, X } from 'lucide-react';
import type { ReactNode } from 'react';
import type { Ride } from '@/types';

/** What the price of a ride covers, what it doesn't, and what waiting costs. */
export function RidePrice({ ride }: { ride: Ride }) {
    return (
        <ul className="grid gap-3 text-lg">
            {ride.included.length > 0 && (
                <Item icon={<Check aria-hidden="true" className="mt-1 size-5 shrink-0 text-primary" />}>
                    Included: {listed(ride.included)}
                </Item>
            )}
            {ride.not_included.length > 0 && (
                <Item icon={<X aria-hidden="true" className="mt-1 size-5 shrink-0 text-muted-foreground" />}>
                    Not included: {listed(ride.not_included)}
                </Item>
            )}
            {ride.waiting && (
                <Item icon={<Clock aria-hidden="true" className="mt-1 size-5 shrink-0 text-primary" />}>
                    Waiting: {ride.waiting}
                </Item>
            )}
        </ul>
    );
}

function Item({ icon, children }: { icon: ReactNode; children: ReactNode }) {
    return (
        <li className="flex gap-3">
            {icon}
            <span className="min-w-0 max-w-prose break-words">{children}</span>
        </li>
    );
}

/** "The driver, fuel and tolls" from the same list as the office keeps. */
function listed(items: string[]): string {
    return new Intl.ListFormat('en').format(items.map((item, index) => (index === 0 ? item : item.toLowerCase())));
}
