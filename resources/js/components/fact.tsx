import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

/** One thing to know at a glance, in a list of them. */
export function Fact({ icon: Icon, children }: { icon: LucideIcon; children: ReactNode }) {
    return (
        <li className="flex items-center gap-2">
            <Icon aria-hidden="true" className="size-5 shrink-0 text-primary" />
            <span>{children}</span>
        </li>
    );
}
