import { Link, usePage } from '@inertiajs/react';
import { PostText } from '@/components/post-text';
import { ScoreSummary } from '@/components/review-list';
import { SiteLayout } from '@/layouts/site-layout';
import { TourPicture } from '@/components/tour-picture';
import type { Photo, Score, SharedProps } from '@/types';

interface Props {
    text: string;
    photo: Photo | null;
    score: Score | null;
}

export default function About({ text, photo, score }: Props) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SiteLayout>
            <article className="mx-auto grid max-w-7xl gap-10 px-5 pt-8 sm:px-8 sm:pt-14 lg:gap-14">
                <h1 className="max-w-[16ch] text-[clamp(2.5rem,7vw,5.5rem)] leading-[0.98] font-bold tracking-[-0.04em] break-words">
                    {site.name}
                </h1>
                {photo && (
                    <TourPicture
                        photo={photo}
                        title={site.name}
                        sizes="(min-width: 1280px) 76rem, 92vw"
                        eager
                        className="aspect-[3/2] rounded-3xl md:aspect-[2/1] md:rounded-[2rem]"
                    />
                )}
                <div className="grid gap-14 lg:grid-cols-[1fr_20rem] lg:gap-20">
                    <div className="grid content-start gap-8 text-lg lg:text-xl">
                        <PostText text={text} />
                        <div className="flex flex-wrap items-center gap-x-6 gap-y-3 text-base">
                            <Link
                                href="/"
                                className="flex min-h-12 items-center rounded-full bg-primary px-7 font-semibold text-primary-foreground outline-none hover:bg-(--brand-deep) focus-visible:ring-[3px] focus-visible:ring-ring/50"
                            >
                                See our trips
                            </Link>
                            {site.has.questions && (
                                <Link
                                    href="/questions"
                                    className="flex min-h-11 items-center font-medium underline underline-offset-4"
                                >
                                    Common questions
                                </Link>
                            )}
                        </div>
                    </div>
                    {score && (
                        <section aria-label="What our guests say">
                            <ScoreSummary score={score} href="/reviews" />
                        </section>
                    )}
                </div>
            </article>
        </SiteLayout>
    );
}
