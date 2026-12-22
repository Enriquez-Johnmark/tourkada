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
                        className="aspect-[3/2] rounded-lg"
                    />
                    <div className="grid gap-2">
                        <Heading className="text-xl font-bold leading-snug tracking-tight">
                            {/* The whole card is the link, and only its title is read aloud. */}
                            <Link
                                href={`/blog/${post.slug}`}
                                className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-lg group-hover:underline group-hover:underline-offset-4 focus-visible:after:ring-[3px] focus-visible:after:ring-ring/50"
                            >
                                {post.title}
                            </Link>
                        </Heading>
                        {post.summary && <p className="text-muted-foreground">{post.summary}</p>}
                        <p className="text-sm">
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
