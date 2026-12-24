import { Link, usePage } from '@inertiajs/react';
import { PostText } from '@/components/post-text';
import { SiteLayout } from '@/layouts/site-layout';
import type { SharedProps } from '@/types';

export default function Impact({ text }: { text: string }) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SiteLayout>
            <article className="mx-auto grid max-w-7xl gap-10 px-5 pt-8 sm:px-8 sm:pt-14 lg:gap-14">
                <h1 className="max-w-[16ch] text-[clamp(2.5rem,7vw,5.5rem)] leading-[0.98] font-bold tracking-[-0.04em]">
                    Our impact
                </h1>
                <div className="grid max-w-prose gap-8 text-lg lg:text-xl">
                    <PostText text={text} />
                    <div className="flex flex-wrap items-center gap-x-6 gap-y-3 text-base">
                        <Link
                            href="/"
                            className="flex min-h-12 items-center rounded-pill bg-primary px-7 font-semibold text-primary-foreground outline-none hover:bg-(--brand-deep) focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        >
                            See our trips
                        </Link>
                        {site.has.about && (
                            <Link
                                href="/about"
                                className="flex min-h-11 items-center font-medium underline underline-offset-4"
                            >
                                About us
                            </Link>
                        )}
                    </div>
                </div>
            </article>
        </SiteLayout>
    );
}
