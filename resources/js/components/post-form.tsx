import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { MarkdownField } from '@/components/markdown-field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { focusFirstError, toSlug } from '@/lib/forms';
import type { Post } from '@/types';

const splitTags = (text: string) => [
    ...new Set(
        text
            .split(',')
            .map((tag) => tag.trim())
            .filter(Boolean),
    ),
];

export function PostForm({ post, categories }: { post?: Post; categories: string[] }) {
    const form = useForm({
        title: post?.title ?? '',
        slug: post?.slug ?? '',
        summary: post?.summary ?? '',
        body: post?.body ?? '',
        category: post?.category ?? '',
        tags: (post?.tags ?? []).join(', '),
    });
    const [slugEdited, setSlugEdited] = useState(post !== undefined);
    const [isPreview, setIsPreview] = useState(false);
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const tagError = errors.tags ?? Object.entries(errors).find(([key]) => key.startsWith('tags.'))?.[1];

    form.transform((data) => ({ ...data, tags: splitTags(data.tags) }));

    const text = (name: keyof typeof data, error = errors[name]) => ({
        id: name,
        value: data[name],
        'aria-invalid': error ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                const options = {
                    preserveScroll: true,
                    onError: () => {
                        setIsPreview(false);
                        focusFirstError();
                    },
                };

                if (post) {
                    form.put(`/posts/${post.id}`, options);
                } else {
                    form.post('/posts', options);
                }
            }}
        >
            <Section title="The post">
                <Field id="title" label="Title" error={errors.title}>
                    <Input
                        {...text('title')}
                        required
                        maxLength={150}
                        onChange={(event) => {
                            const title = event.target.value;
                            setData({ ...data, title, slug: slugEdited ? data.slug : toSlug(title) });
                        }}
                    />
                </Field>
                <Field
                    id="summary"
                    label="Summary"
                    hint="One or two sentences for the list of posts and for search results."
                    error={errors.summary}
                >
                    <Textarea {...text('summary')} rows={2} maxLength={320} />
                </Field>
                <MarkdownField
                    id="body"
                    label="Text"
                    rows={16}
                    maxLength={20_000}
                    value={data.body}
                    onChange={(body) => setData('body', body)}
                    error={errors.body}
                    isPreview={isPreview}
                    onPreview={setIsPreview}
                />
            </Section>
            <Section title="Where people find it">
                <Field
                    id="slug"
                    label="Web address"
                    hint="The last part of the post's link. Use small letters, numbers and dashes."
                    error={errors.slug}
                >
                    <Input
                        {...text('slug')}
                        required
                        maxLength={150}
                        onChange={(event) => {
                            setSlugEdited(true);
                            setData('slug', event.target.value);
                        }}
                    />
                </Field>
                <Pair>
                    <Field
                        id="category"
                        label="Category (optional)"
                        hint="Such as Travel tips."
                        error={errors.category}
                    >
                        <Input {...text('category')} list="categories" maxLength={60} />
                        <datalist id="categories">
                            {categories.map((category) => (
                                <option key={category} value={category} />
                            ))}
                        </datalist>
                    </Field>
                    <Field
                        id="tags"
                        label="Tags (optional)"
                        hint="Up to 10, with a comma between them."
                        error={tagError}
                    >
                        <Input {...text('tags', tagError)} />
                    </Field>
                </Pair>
            </Section>
            <SaveBar label={post ? 'Save changes' : 'Save draft'} processing={form.processing} error={errors.status} />
        </form>
    );
}
