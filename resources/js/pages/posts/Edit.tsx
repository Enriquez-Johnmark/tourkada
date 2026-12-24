import { useForm, usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { CoverPhoto } from '@/components/cover-photo';
import { Field, FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { PostForm } from '@/components/post-form';
import { PostStatusBadge } from '@/components/post-status';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Post, SharedProps } from '@/types';

interface Props {
    post: Post;
    missing: string[];
    categories: string[];
    is_live: boolean;
}

export default function Edit({ post, missing, categories, is_live }: Props) {
    const { errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const path = `/posts/${post.id}`;

    return (
        <PortalLayout
            isForm
            title={post.title}
            back={{ href: '/posts', label: 'blog' }}
            badges={<PostStatusBadge publishedAt={post.published_at} />}
            actions={
                <>
                    {is_live && (
                        <Button asChild variant="outline">
                            <a href={`/blog/${post.slug}`}>See it on the site</a>
                        </Button>
                    )}
                    {!is_live && missing.length === 0 && (
                        <ConfirmButton
                            label="Publish now"
                            title={`Publish ${post.title}?`}
                            description="Everyone can read it right away. Save any changes on this page first."
                            href={`${path}/publication`}
                            variant="default"
                        />
                    )}
                    {post.published_at && (
                        <ConfirmButton
                            label={is_live ? 'Take off the site' : 'Stop the schedule'}
                            title={`Move ${post.title} back to draft?`}
                            description="Visitors won't see it until you publish it again."
                            href={`${path}/publication`}
                            method="delete"
                        />
                    )}
                    <ConfirmButton
                        label="Delete"
                        title={`Delete ${post.title}?`}
                        description="The post and its photo are deleted for good."
                        href={path}
                        method="delete"
                    />
                </>
            }
        >
            <FieldError message={errors.status} />
            {!post.published_at && missing.length > 0 && (
                <p className="rounded-md border bg-card px-3 py-2 text-sm">
                    Before you can publish, add {missing.join(' and ')}.
                </p>
            )}
            {!post.published_at && missing.length === 0 && <Schedule path={path} />}
            <CoverPhoto
                path={`${path}/cover`}
                cover={post.cover}
                hint="JPEG, PNG or WebP, up to 10 MB. It shows above the post and in the list."
            />
            <PostForm key={post.id} post={post} categories={categories} />
        </PortalLayout>
    );
}

function Schedule({ path }: { path: string }) {
    const form = useForm({ publish_at: '' });

    return (
        <Section title="Publish later">
            <form
                className="flex flex-wrap items-end gap-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(`${path}/publication`, { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Field id="publish_at" label="Appears on (Philippine time)" error={form.errors.publish_at}>
                    <Input
                        id="publish_at"
                        type="datetime-local"
                        required
                        aria-invalid={form.errors.publish_at ? true : undefined}
                        value={form.data.publish_at}
                        onChange={(event) => form.setData('publish_at', event.target.value)}
                    />
                </Field>
                <Button type="submit" variant="outline" disabled={form.processing}>
                    Schedule
                </Button>
            </form>
        </Section>
    );
}
