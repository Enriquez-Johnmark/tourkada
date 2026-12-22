import { Link } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { Pagination } from '@/components/pagination';
import { PostStatusBadge } from '@/components/post-status';
import { SearchForm } from '@/components/search-form';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import type { Paginated, Post } from '@/types';

interface Props {
    posts: Paginated<Post>;
    status: 'draft' | 'scheduled' | 'published' | null;
    search: string;
}

const statusFilters = [
    { value: null, label: 'All' },
    { value: 'draft', label: 'Drafts' },
    { value: 'scheduled', label: 'Scheduled' },
    { value: 'published', label: 'Published' },
];

export default function Index({ posts, status, search }: Props) {
    const isFiltered = status !== null || search !== '';

    return (
        <PortalLayout
            title="Blog"
            actions={
                <Button asChild>
                    <Link href="/posts/create">New post</Link>
                </Button>
            }
        >
            <div className="flex flex-wrap items-center justify-between gap-3">
                <FilterTabs
                    label="Status"
                    current={status}
                    options={statusFilters}
                    href={(value) => (value ? `/posts?status=${value}` : '/posts')}
                />
                <SearchForm
                    href="/posts"
                    search={search}
                    label="Search posts"
                    filters={status ? { status } : undefined}
                />
            </div>
            {posts.data.length === 0 ? (
                <p className="text-muted-foreground">
                    {isFiltered
                        ? 'No posts match.'
                        : 'No posts yet. Travel tips and stories help people find your trips in a search.'}
                </p>
            ) : (
                <div className="rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Post</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="hidden sm:table-cell">Category</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {posts.data.map((post) => (
                                <TableRow key={post.id}>
                                    <TableCell className="font-medium whitespace-normal">
                                        <Link
                                            href={`/posts/${post.id}/edit`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {post.title}
                                        </Link>
                                    </TableCell>
                                    <TableCell className="whitespace-normal">
                                        <PostStatusBadge publishedAt={post.published_at} />
                                    </TableCell>
                                    <TableCell className="hidden sm:table-cell">{post.category}</TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Pagination page={posts} />
        </PortalLayout>
    );
}
