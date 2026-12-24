import { useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import { CoverPhoto } from '@/components/cover-photo';
import { Field, FieldError } from '@/components/field';
import { Fold, FoldList } from '@/components/fold';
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
    impact: string | null;
    photo: Photo | null;
    questions: Question[];
}

const MAX_QUESTIONS = 30;

export default function SitePages({ about, impact, photo, questions }: Props) {
    return (
        <PortalLayout
            isForm
            title="About, impact and questions"
            back={{ href: '/settings', label: 'settings' }}
            actions={
                <>
                    {about && (
                        <Button asChild variant="outline">
                            <a href="/about">See About</a>
                        </Button>
                    )}
                    {impact && (
                        <Button asChild variant="outline">
                            <a href="/our-impact">See Our impact</a>
                        </Button>
                    )}
                    {questions.length > 0 && (
                        <Button asChild variant="outline">
                            <a href="/questions">See Common questions</a>
                        </Button>
                    )}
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
            <PagesForm about={about} impact={impact} questions={questions} />
        </PortalLayout>
    );
}

let nextKey = 0;
const withKey = (question: Question) => ({ ...question, key: `question-${nextKey++}` });

function PagesForm({ about, impact, questions }: Pick<Props, 'about' | 'impact' | 'questions'>) {
    const form = useForm({ about: about ?? '', impact: impact ?? '', questions: questions.map(withKey) });
    const [isPreview, setIsPreview] = useState(false);
    const [isImpactPreview, setIsImpactPreview] = useState(false);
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
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/site', {
                    preserveScroll: true,
                    onError: () => {
                        setIsPreview(false);
                        setIsImpactPreview(false);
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
            <Section title="Our impact">
                <MarkdownField
                    id="impact"
                    label="What you do for the places you go to"
                    rows={8}
                    maxLength={20_000}
                    value={data.impact}
                    onChange={(impact) => setData('impact', impact)}
                    error={errors.impact}
                    isPreview={isImpactPreview}
                    onPreview={setIsImpactPreview}
                />
            </Section>
            <Section title="Common questions">
                <FoldList>
                    {data.questions.map((item, index) => (
                        <Fold
                            key={item.key}
                            title={`Question ${index + 1}`}
                            summary={item.question || 'Not filled in yet'}
                            startsOpen={item.question === ''}
                            hasError={Object.keys(errors).some((key) => key.startsWith(`questions.${index}.`))}
                        >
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
                            <div>
                                <Button
                                    type="button"
                                    variant="outline"
                                    onClick={() =>
                                        setData(
                                            'questions',
                                            data.questions.filter(({ key }) => key !== item.key),
                                        )
                                    }
                                >
                                    Remove question {index + 1}
                                </Button>
                            </div>
                        </Fold>
                    ))}
                </FoldList>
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
            <SaveBar
                label="Save pages"
                processing={form.processing}
                isDirty={form.isDirty}
                error={form.hasErrors ? (errors.status ?? 'Check the marked fields.') : null}
            />
        </form>
    );
}
