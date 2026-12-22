import { router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { Field, FieldError } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Star } from '@/components/stars';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { formatDay } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { cn } from 'cn';

interface Props {
    /** The signed address of this page, which also takes the review. */
    action: string;
    title: string;
    departs_on: string;
    review: { rating: number; author: string; body: string | null; is_hidden: boolean } | null;
}

const meanings = ['Bad', 'Not great', 'Okay', 'Good', 'Great'];

export default function WriteReview({ action, title, departs_on, review }: Props) {
    const form = useForm({
        rating: review?.rating ?? null,
        author: review?.author ?? '',
        body: review?.body ?? '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <SitePage
            title={review ? 'Your review' : `How was ${title}?`}
            intro={`${review ? `${title}, ` : 'Your trip on '}${formatDay(departs_on)}.`}
        >
            <div className="mx-auto max-w-7xl px-5 pt-10 sm:px-8">
                <form
                    className="grid max-w-xl gap-8"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(action, { onError: focusFirstError });
                    }}
                >
                    {review?.is_hidden && (
                        <p role="status" className="rounded-2xl bg-(--brand-tint) px-5 py-4">
                            We took this review off the site. If you think that’s wrong, contact us.
                        </p>
                    )}
                    <StarsInput
                        value={data.rating}
                        onChange={(rating) => setData('rating', rating)}
                        error={errors.rating}
                    />
                    <Field
                        id="body"
                        label="What should other travellers know? (optional)"
                        hint="Please leave out phone numbers, addresses and other people’s names."
                        error={errors.body}
                    >
                        <Textarea
                            id="body"
                            className="text-base"
                            rows={7}
                            maxLength={3000}
                            aria-invalid={errors.body ? true : undefined}
                            value={data.body}
                            onChange={(event) => setData('body', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="author"
                        label="Name to show"
                        hint="A first name is enough. Everyone can see it."
                        error={errors.author}
                    >
                        <Input
                            id="author"
                            className="h-12 text-base"
                            required
                            maxLength={60}
                            autoComplete="given-name"
                            aria-invalid={errors.author ? true : undefined}
                            value={data.author}
                            onChange={(event) => setData('author', event.target.value)}
                        />
                    </Field>
                    <FieldError message={errors.status} />
                    <div className="flex flex-wrap items-center gap-3">
                        <Button type="submit" className="h-13 px-7 text-base font-semibold" disabled={form.processing}>
                            {review ? 'Save changes' : 'Publish my review'}
                        </Button>
                        {review && <DeleteReview action={action} />}
                    </div>
                    <p className="text-muted-foreground">
                        Your review, the name above and the month of your trip appear on this site. Open the link in our
                        email again to change or delete it. After 60 days, ask us.
                    </p>
                </form>
            </div>
        </SitePage>
    );
}

function StarsInput({
    value,
    onChange,
    error,
}: {
    value: number | null;
    onChange: (rating: number) => void;
    error?: string;
}) {
    const [pointed, setPointed] = useState<number>();
    const shown = pointed ?? value ?? 0;

    return (
        <fieldset className="grid gap-2" onMouseLeave={() => setPointed(undefined)}>
            <legend className="mb-2 text-sm font-medium">Your rating</legend>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
                <div className="-ml-1.5 flex">
                    {meanings.map((meaning, index) => {
                        const rating = index + 1;

                        return (
                            <label
                                key={meaning}
                                className="relative cursor-pointer rounded-xl p-1.5 has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                                onMouseEnter={() => setPointed(rating)}
                            >
                                <input
                                    type="radio"
                                    name="rating"
                                    required
                                    className="absolute inset-0 cursor-pointer opacity-0"
                                    aria-invalid={error ? true : undefined}
                                    checked={value === rating}
                                    onChange={() => onChange(rating)}
                                />
                                <Star
                                    className={cn(
                                        'size-10 transition-colors sm:size-12',
                                        rating > shown && 'text-foreground/20',
                                    )}
                                />
                                <span className="sr-only">
                                    {rating} of 5: {meaning}
                                </span>
                            </label>
                        );
                    })}
                </div>
                <span aria-hidden="true" className="text-xl font-semibold">
                    {meanings[shown - 1]}
                </span>
            </div>
            <FieldError message={error} />
        </fieldset>
    );
}

function DeleteReview({ action }: { action: string }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button type="button" variant="outline" className="h-13 px-6 text-base">
                    Delete it
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete your review?</AlertDialogTitle>
                    <AlertDialogDescription>
                        It leaves the site at once, with our answer to it. You can write a new one with the same link.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Keep it</AlertDialogCancel>
                    {/* The form is drawn again, because what it holds is gone. */}
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => router.delete(action, { preserveState: false })}
                    >
                        Delete review
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
