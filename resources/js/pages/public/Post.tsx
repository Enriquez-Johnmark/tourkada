import { Link } from '@inertiajs/react';
import { PostList } from '@/components/post-list';
import { PostText } from '@/components/post-text';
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

const onBrandLink =
    'rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-white';

export default function Post({ post, body, tags, more }: Props) {
    return (
        <SiteLayout
            header={
                <div
                    className={`mx-auto grid max-w-6xl gap-3 px-5 pt-4 sm:px-8 ${post.cover ? 'pb-28 sm:pb-36' : 'pb-10'}`}
                >
                    <Link href="/blog" className={`${onBrandLink} flex min-h-11 w-fit items-center font-medium`}>
                        All posts
                    </Link>
                    <h1 className="max-w-[24ch] text-[clamp(2rem,5.5vw,3.5rem)] font-bold leading-[1.02] tracking-[-0.03em]">
                        {post.title}
                    </h1>
                    <p className="text-lg">
                        <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>
                        {post.category && (
                            <>
                                <span aria-hidden="true"> · </span>
                                <Link
                                    href={`/blog?category=${encodeURIComponent(post.category)}`}
                                    className={`${onBrandLink} inline-flex min-h-11 items-center`}
                                >
                                    {post.category}
                                </Link>
                            </>
                        )}
                    </p>
                </div>
            }
        >
            <div className="mx-auto grid max-w-6xl gap-20 px-5 sm:px-8">
                <article className={`grid gap-10 ${post.cover ? '' : 'pt-12'}`}>
                    {post.cover && (
                        <TourPicture
                            photo={post.cover}
                            title={post.title}
                            sizes="(min-width: 1152px) 68rem, 92vw"
                            eager
                            className="relative -mt-20 aspect-[3/2] rounded-lg sm:-mt-28 md:aspect-[5/2]"
                        />
                    )}
                    <div className="grid gap-8 text-lg">
                        {post.summary && <p className="max-w-[55ch] text-xl font-medium">{post.summary}</p>}
                        {body && <PostText text={body} />}
                        {tags.length > 0 && (
                            <ul className="flex flex-wrap gap-3 text-base" aria-label="Tags">
                                {tags.map((tag) => (
                                    <li key={tag}>
                                        <Link
                                            href={`/blog?tag=${encodeURIComponent(tag)}`}
                                            className="flex min-h-11 items-center rounded-lg border border-(--brand-line) bg-(--brand-tint) px-4 outline-none hover:border-primary focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                        >
                                            {tag}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        )}
                        <Link
                            href="/"
                            className="flex min-h-12 w-fit items-center rounded-md bg-primary px-6 font-medium text-primary-foreground outline-none hover:bg-(--brand-deep) focus-visible:ring-[3px] focus-visible:ring-ring/50"
                        >
                            See the trips you can book
                        </Link>
                    </div>
                </article>
                {more.length > 0 && (
                    <section aria-labelledby="more" className="grid gap-8">
                        <h2 id="more" className="text-3xl font-bold tracking-tight">
                            Read next
                        </h2>
                        <PostList posts={more} heading="h3" />
                    </section>
                )}
            </div>
        </SiteLayout>
    );
}
