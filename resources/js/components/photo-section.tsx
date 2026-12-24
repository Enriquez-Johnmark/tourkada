import { router, useForm } from '@inertiajs/react';
import { cn } from 'cn';
import { ArrowLeft, ArrowRight } from 'lucide-react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { photoSources, pictureTypes } from '@/lib/pictures';
import type { PackagePhoto } from '@/types';

interface Props {
    photos: PackagePhoto[];
    /** Where a new photo goes, such as `/packages/1/photos`. */
    addTo: string;
    /** The start of the address of each photo, such as `/package-photos`. */
    base: string;
}

/** The photos of a package or a boat, in the order that guests see them. */
export function PhotoSection({ photos, addTo, base }: Props) {
    return (
        <Section title="Photos" hint="Each photo is saved as soon as you add it.">
            {photos.length > 0 && (
                <ul className="grid gap-5 sm:grid-cols-2">
                    {photos.map((photo, index) => (
                        <Photo key={photo.id} base={base} photo={photo} index={index} count={photos.length} />
                    ))}
                </ul>
            )}
            <NewPhoto addTo={addTo} isFirst={photos.length === 0} />
        </Section>
    );
}

function Photo({ base, photo, index, count }: { base: string; photo: PackagePhoto; index: number; count: number }) {
    const path = `${base}/${photo.id}`;
    const form = useForm({ description: photo.description });
    const [isMoving, setIsMoving] = useState(false);
    const id = `photo-${photo.id}`;
    const place = `photo ${index + 1}`;

    const moveTo = (position: number) =>
        router.put(
            `${path}/position`,
            { position },
            { preserveScroll: true, onStart: () => setIsMoving(true), onFinish: () => setIsMoving(false) },
        );

    return (
        <li className="grid content-start gap-3">
            <img
                {...photoSources(photo)}
                sizes="(min-width: 640px) 24rem, 90vw"
                loading="lazy"
                alt={photo.description}
                className="aspect-[3/2] w-full rounded-md bg-muted object-cover"
            />
            <div className="flex items-center gap-1">
                <p className="mr-auto text-sm font-medium">{index === 0 ? 'Main photo' : `Photo ${index + 1}`}</p>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`Move ${place} earlier`}
                    disabled={index === 0 || isMoving}
                    onClick={() => moveTo(index - 1)}
                >
                    <ArrowLeft />
                </Button>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`Move ${place} later`}
                    disabled={index === count - 1 || isMoving}
                    onClick={() => moveTo(index + 1)}
                >
                    <ArrowRight />
                </Button>
                <ConfirmButton
                    label="Remove"
                    title={`Remove ${place}?`}
                    description={`“${photo.description}” is deleted for good.`}
                    href={path}
                    method="delete"
                />
            </div>
            <form
                className="flex items-end gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(path, { preserveScroll: true, onSuccess: () => form.setDefaults() });
                }}
            >
                <div className="flex-1">
                    <Field id={id} label="What it shows" error={form.errors.description}>
                        <Input
                            id={id}
                            required
                            maxLength={200}
                            aria-invalid={form.errors.description ? true : undefined}
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                        />
                    </Field>
                </div>
                {form.isDirty && (
                    <Button type="submit" variant="outline" disabled={form.processing}>
                        Save
                    </Button>
                )}
            </form>
        </li>
    );
}

function NewPhoto({ addTo, isFirst }: { addTo: string; isFirst: boolean }) {
    const form = useForm<{ photo: File | null; description: string }>({ photo: null, description: '' });
    // A file field can only be emptied by drawing it again...
    const [round, setRound] = useState(0);

    return (
        <form
            className={cn('grid gap-5', !isFirst && 'border-t pt-5')}
            onSubmit={(event) => {
                event.preventDefault();
                form.post(addTo, {
                    preserveScroll: true,
                    onSuccess: () => {
                        form.reset();
                        setRound(round + 1);
                    },
                });
            }}
        >
            <Field
                id="photo"
                label="Add a photo"
                hint={`JPEG, PNG or WebP, up to 10 MB.${isFirst ? ' The first photo is the one people see in lists.' : ''}`}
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
                hint="Read aloud to guests who can't see it, such as “Two tarsiers on a branch”."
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
                    {form.processing ? 'Adding…' : 'Add photo'}
                </Button>
            </div>
        </form>
    );
}
