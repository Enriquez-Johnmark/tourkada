import { Link } from '@inertiajs/react';
import { PostList } from '@/components/post-list';
import { PostText } from '@/components/post-text';
import { BackLink } from '@/components/site-page';
import { TourPicture } from '@/components/tour-picture';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDate } from '@/lib/format';
import type { PostSummary } from '@/types';

interface Props {
    post: PostSummary;
    body: string | null;
    tags: string[];
    more: PostSummary[];
}

export default function Post({ post, body, tags, more }: Props) {
    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-20 px-5 pt-3 sm:px-8 sm:pt-6 lg:gap-28">
                <article className="grid gap-10 lg:gap-14">
                    <div className="grid gap-4">
                        <BackLink href="/blog" label="All posts" />
                        <h1 className="max-w-[20ch] text-[clamp(2.25rem,6vw,4.75rem)] font-bold leading-[0.99] tracking-[-0.04em]">
                            {post.title}
                        </h1>
                        <p className="text-lg text-muted-foreground">
                            <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>
                            {post.category && (
                                <>
                                    <span aria-hidden="true"> · </span>
                                    <Link
                                        href={`/blog?category=${encodeURIComponent(post.category)}`}
                                        className="inline-flex min-h-11 items-center rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring"
                                    >
                                        {post.category}
                                    </Link>
                                </>
                            )}
                        </p>
                    </div>
                    {post.cover && (
                        <TourPicture
                            photo={post.cover}
                            title={post.title}
                            sizes="(min-width: 1280px) 76rem, 92vw"
                            eager
                            className="aspect-[3/2] rounded-3xl md:aspect-[2/1] md:rounded-[2rem]"
                        />
                    )}
                    <div className="mx-auto grid w-full max-w-[42rem] gap-8 text-lg">
                        {post.summary && (
                            <p className="text-2xl leading-snug font-medium tracking-tight">{post.summary}</p>
                        )}
                        {body && <PostText text={body} />}
                        {tags.length > 0 && (
                            <ul className="flex flex-wrap gap-3 text-base" aria-label="Tags">
                                {tags.map((tag) => (
                                    <li key={tag}>
                                        <Link
                                            href={`/blog?tag=${encodeURIComponent(tag)}`}
                                            className="flex min-h-11 items-center rounded-full border px-5 outline-none hover:border-primary focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                        >
                                            {tag}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        )}
                        <Link
                            href="/"
                            className="flex min-h-12 w-fit items-center rounded-full bg-primary px-7 font-semibold text-primary-foreground outline-none hover:bg-(--brand-deep) focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        >
                            See the trips you can book
                        </Link>
                    </div>
                </article>
                {more.length > 0 && (
                    <section aria-labelledby="more" className="grid gap-8">
                        <h2 id="more" className="text-[clamp(1.875rem,4vw,3rem)] font-bold tracking-[-0.03em]">
                            Read next
                        </h2>
                        <PostList posts={more} heading="h3" />
                    </section>
                )}
            </div>
        </SiteLayout>
    );
}
