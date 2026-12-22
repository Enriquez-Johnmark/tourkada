import { Link } from '@inertiajs/react';
import { TourPicture } from '@/components/tour-picture';
import { formatDate } from '@/lib/format';
import type { PostSummary } from '@/types';

/** Posts on the booking site. `heading` is the level of their titles. */
export function PostList({ posts, heading: Heading }: { posts: PostSummary[]; heading: 'h2' | 'h3' }) {
    return (
        <ul className="grid gap-x-8 gap-y-12 sm:grid-cols-2 lg:grid-cols-3">
            {posts.map((post) => (
                <li key={post.slug} className="group relative grid content-start gap-4">
                    <TourPicture
                        photo={post.cover}
                        title={post.title}
                        sizes="(min-width: 1024px) 22rem, (min-width: 640px) 45vw, 92vw"
                        className="aspect-[3/2] rounded-3xl *:transition-transform *:duration-700 *:ease-out group-hover:*:scale-[1.04]"
                    />
                    <div className="grid gap-2">
                        <Heading className="text-2xl font-bold leading-tight tracking-[-0.02em]">
                            {/* The whole card is the link, and only its title is read aloud. */}
                            <Link
                                href={`/blog/${post.slug}`}
                                className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring focus-visible:after:ring-offset-4"
                            >
                                {post.title}
                            </Link>
                        </Heading>
                        {post.summary && <p className="text-muted-foreground">{post.summary}</p>}
                        <p className="text-sm font-medium">
                            {formatDate(post.published_at)}
                            {post.category && (
                                <>
                                    <span aria-hidden="true"> · </span>
                                    {post.category}
                                </>
                            )}
                        </p>
                    </div>
                </li>
            ))}
        </ul>
    );
}
