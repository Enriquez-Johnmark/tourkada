import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';
import { SiteLayout } from '@/layouts/site-layout';

interface Props {
    title: string;
    /** One line under the title. */
    intro?: ReactNode;
    /** Where "Back" goes. */
    back?: { href: string; label: string };
    children: ReactNode;
}

/** A task page of the booking site: a large title, and the work below it. */
export function SitePage({ title, intro, back, children }: Props) {
    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-3 px-5 pt-6 sm:px-8 sm:pt-10">
                {back && <BackLink {...back} />}
                <h1 className="max-w-[20ch] text-[clamp(2.25rem,5.5vw,4rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                    {title}
                </h1>
                {intro && <p className="max-w-[60ch] text-lg text-muted-foreground sm:text-xl">{intro}</p>}
            </div>
            {children}
        </SiteLayout>
    );
}

export function BackLink({ href, label }: { href: string; label: string }) {
    return (
        <Link
            href={href}
            className="group flex min-h-11 w-fit items-center gap-2 rounded-sm font-medium outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
        >
            <ArrowLeft aria-hidden="true" className="size-5 transition-transform group-hover:-translate-x-1" />
            {label}
        </Link>
    );
}
