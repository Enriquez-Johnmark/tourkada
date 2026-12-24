import { cn } from 'cn';
import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';
import { photoSources, pictureTypes } from '@/lib/pictures';
import type { Photo } from '@/types';

interface Props {
    /** Where the photo is sent, and removed. */
    path: string;
    cover: Photo | null;
    hint: string;
}

/** One photo with its description, saved on its own because a picture is large. */
export function CoverPhoto({ path, cover, hint }: Props) {
    const form = useForm<{ photo: File | null; description: string }>({ photo: null, description: '' });
    // A file field can only be emptied by drawing it again...
    const [round, setRound] = useState(0);

    return (
        <Section title="Photo" hint="It is saved on its own, as soon as you press Save photo.">
            {cover && (
                <div className="grid max-w-sm gap-3">
                    <img
                        {...photoSources(cover)}
                        sizes="24rem"
                        alt={cover.description}
                        className="aspect-[3/2] w-full rounded-md bg-muted object-cover"
                    />
                    <div className="flex items-center justify-between gap-3">
                        <p className="text-sm">{cover.description}</p>
                        <ConfirmButton
                            label="Remove photo"
                            title="Remove this photo?"
                            description={`“${cover.description}” is deleted for good.`}
                            href={path}
                            method="delete"
                        />
                    </div>
                </div>
            )}
            <form
                className={cn('grid gap-5', cover && 'border-t pt-5')}
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(path, {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => {
                            form.reset();
                            setRound(round + 1);
                        },
                    });
                }}
            >
                <Field
                    id="photo"
                    label={cover ? 'Use another photo' : 'Add a photo'}
                    hint={hint}
                    error={form.errors.photo}
                >
                    <Input
                        key={round}
                        id="photo"
                        type="file"
                        required
                        accept={pictureTypes}
                        aria-invalid={form.errors.photo ? true : undefined}
                        onChange={(event) => form.setData('photo', event.target.files?.[0] ?? null)}
                    />
                </Field>
                <Field
                    id="photo_description"
                    label="What it shows"
                    hint="Read aloud to people who can't see it, such as “Two tarsiers on a branch”."
                    error={form.errors.description}
                >
                    <Input
                        id="photo_description"
                        required
                        maxLength={200}
                        aria-invalid={form.errors.description ? true : undefined}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                    />
                </Field>
                <div>
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        {form.processing ? 'Saving…' : 'Save photo'}
                    </Button>
                </div>
            </form>
        </Section>
    );
}
