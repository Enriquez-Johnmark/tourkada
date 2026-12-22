import { Link, usePage } from '@inertiajs/react';
import { Pagination } from '@/components/pagination';
import { PostList } from '@/components/post-list';
import { SitePage } from '@/components/site-page';
import type { Paginated, PostSummary, SharedProps } from '@/types';

interface Props {
    posts: Paginated<PostSummary>;
    category: string | null;
    tag: string | null;
}

export default function Blog({ posts, category, tag }: Props) {
    const { site } = usePage<SharedProps>().props;
    const topic = category ?? tag;

    return (
        <SitePage
            title={topic ?? 'Travel stories and tips'}
            intro={topic ? undefined : `From the people who run ${site.name} trips.`}
            back={topic ? { href: '/blog', label: 'All posts' } : undefined}
        >
            <div className="mx-auto grid max-w-6xl gap-12 px-5 pt-12 sm:px-8">
                {posts.data.length === 0 ? (
                    <div className="grid gap-2 text-lg">
                        <p>Nothing here yet.</p>
                        <Link href="/" className="flex min-h-11 w-fit items-center underline underline-offset-4">
                            See the trips you can book
                        </Link>
                    </div>
                ) : (
                    <PostList posts={posts.data} heading="h2" />
                )}
                <Pagination page={posts} />
            </div>
        </SitePage>
    );
}
