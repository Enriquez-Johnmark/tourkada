import { Link, useForm } from '@inertiajs/react';
import { Plus, X } from 'lucide-react';
import { useState } from 'react';
import { CoverPhoto } from '@/components/cover-photo';
import { Field, FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { MarkdownField } from '@/components/markdown-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { Photo, Question } from '@/types';

interface Props {
    about: string | null;
    photo: Photo | null;
    questions: Question[];
}

const MAX_QUESTIONS = 30;

export default function SitePages({ about, photo, questions }: Props) {
    return (
        <PortalLayout
            title="Pages of your site"
            actions={
                <>
                    <Button asChild variant="outline">
                        <Link href="/settings/site/look">Look</Link>
                    </Button>
                    <Button asChild variant="outline">
                        <Link href="/settings/site/first-page">First page</Link>
                    </Button>
                    <Button asChild variant="outline">
                        <Link href="/settings/site/places">Where you run trips</Link>
                    </Button>
                    {about && (
                        <Button asChild variant="outline">
                            <a href="/about">See About</a>
                        </Button>
                    )}
                    {questions.length > 0 && (
                        <Button asChild variant="outline">
                            <a href="/questions">See Common questions</a>
                        </Button>
                    )}
                    <Button asChild variant="outline">
                        <Link href="/settings/button">Booking button</Link>
                    </Button>
                    <Button variant="outline" asChild>
                        <Link href="/settings">Back to settings</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose">
                Travellers want to know who they travel with. A page appears on your site, with a link to it, once you
                write something here.
            </p>
            <CoverPhoto
                path="/settings/site/photo"
                cover={photo}
                hint="JPEG, PNG or WebP, up to 10 MB. It shows at the top of About. Your own team on a trip works best."
            />
            <PagesForm about={about} questions={questions} />
        </PortalLayout>
    );
}

let nextKey = 0;
const withKey = (question: Question) => ({ ...question, key: `question-${nextKey++}` });

function PagesForm({ about, questions }: Pick<Props, 'about' | 'questions'>) {
    const form = useForm({ about: about ?? '', questions: questions.map(withKey) });
    const [isPreview, setIsPreview] = useState(false);
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const change = (key: string, changes: Partial<Question>) =>
        setData(
            'questions',
            data.questions.map((item) => (item.key === key ? { ...item, ...changes } : item)),
        );

    form.transform((data) => ({
        ...data,
        questions: data.questions.map(({ question, answer }) => ({ question, answer })),
    }));

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/site', {
                    preserveScroll: true,
                    onError: () => {
                        setIsPreview(false);
                        focusFirstError();
                    },
                });
            }}
        >
            <Section title="About">
                <MarkdownField
                    id="about"
                    label="Text"
                    rows={14}
                    maxLength={20_000}
                    value={data.about}
                    onChange={(about) => setData('about', about)}
                    error={errors.about}
                    isPreview={isPreview}
                    onPreview={setIsPreview}
                />
            </Section>
            <Section title="Common questions">
                {data.questions.map((item, index) => (
                    <fieldset key={item.key} className="grid gap-3 rounded-lg border bg-card p-4">
                        <legend className="sr-only">Question {index + 1}</legend>
                        <div className="flex items-center justify-between">
                            <span className="text-sm font-medium">Question {index + 1}</span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                aria-label={`Remove question ${index + 1}`}
                                onClick={() =>
                                    setData(
                                        'questions',
                                        data.questions.filter(({ key }) => key !== item.key),
                                    )
                                }
                            >
                                <X />
                            </Button>
                        </div>
                        <Field
                            id={`${item.key}-question`}
                            label="What they ask"
                            error={errors[`questions.${index}.question`]}
                        >
                            <Input
                                id={`${item.key}-question`}
                                required
                                maxLength={200}
                                aria-invalid={errors[`questions.${index}.question`] ? true : undefined}
                                value={item.question}
                                onChange={(event) => change(item.key, { question: event.target.value })}
                            />
                        </Field>
                        <Field
                            id={`${item.key}-answer`}
                            label="Your answer"
                            error={errors[`questions.${index}.answer`]}
                        >
                            <Textarea
                                id={`${item.key}-answer`}
                                rows={3}
                                required
                                maxLength={3000}
                                aria-invalid={errors[`questions.${index}.answer`] ? true : undefined}
                                value={item.answer}
                                onChange={(event) => change(item.key, { answer: event.target.value })}
                            />
                        </Field>
                    </fieldset>
                ))}
                <FieldError message={errors.questions} />
                {data.questions.length < MAX_QUESTIONS && (
                    <div>
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() =>
                                setData('questions', [...data.questions, withKey({ question: '', answer: '' })])
                            }
                        >
                            <Plus />
                            Add a question
                        </Button>
                    </div>
                )}
            </Section>
            <SaveBar label="Save pages" processing={form.processing} error={errors.status} />
        </form>
    );
}
