import { Field } from '@/components/field';
import { PostText } from '@/components/post-text';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';

interface Props {
    id: string;
    label: string;
    rows: number;
    maxLength: number;
    value: string;
    onChange: (text: string) => void;
    error?: string;
    isPreview: boolean;
    onPreview: (isPreview: boolean) => void;
}

/** A long text in Markdown, with a look at how visitors see it. */
export function MarkdownField({ id, label, rows, maxLength, value, onChange, error, isPreview, onPreview }: Props) {
    return (
        <>
            {isPreview ? (
                <section aria-label="Preview" className="rounded-lg border bg-card p-4 sm:p-6">
                    <PostText text={value} />
                </section>
            ) : (
                <Field
                    id={id}
                    label={label}
                    hint="Leave an empty line between paragraphs. Start a line with ## for a heading or - for a list. Write **bold** for bold, and [our trips](/) for a link."
                    error={error}
                >
                    <Textarea
                        className="min-h-56"
                        id={id}
                        rows={rows}
                        maxLength={maxLength}
                        aria-invalid={error ? true : undefined}
                        value={value}
                        onChange={(event) => onChange(event.target.value)}
                    />
                </Field>
            )}
            <div>
                <Button
                    type="button"
                    variant="outline"
                    disabled={!isPreview && value.trim() === ''}
                    onClick={() => onPreview(!isPreview)}
                >
                    {isPreview ? 'Keep writing' : 'See how the text looks'}
                </Button>
            </div>
        </>
    );
}
