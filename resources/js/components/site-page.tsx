import { Link } from '@inertiajs/react';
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

/** A task page of the booking site: a short title on the brand color, and the work below it. */
export function SitePage({ title, intro, back, children }: Props) {
    return (
        <SiteLayout
            header={
                <div className="mx-auto grid max-w-6xl gap-2 px-5 pb-10 pt-4 sm:px-8">
                    {back && (
                        <Link
                            href={back.href}
                            className="flex min-h-11 w-fit items-center rounded-sm font-medium underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-white"
                        >
                            {back.label}
                        </Link>
                    )}
                    <h1 className="text-[clamp(1.875rem,5vw,3rem)] font-bold leading-tight tracking-[-0.02em]">
                        {title}
                    </h1>
                    {intro && <p className="text-lg">{intro}</p>}
                </div>
            }
        >
            {children}
        </SiteLayout>
    );
}
