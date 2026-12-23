import { Link, useForm, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';
import { Field } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { type FirstPage as Chosen, SiteHero, usualHeadline, usualText } from '@/components/site-hero';
import type { Tour } from '@/components/tour-card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { photoSources, pictureTypes } from '@/lib/pictures';
import type { SharedProps } from '@/types';

interface Props {
    first_page: Chosen;
    tours: Tour[];
    today: string;
}

const noFilters = { date: null, guests: 1, place: null, kind: null, length: null };

export default function FirstPage({ first_page, tours, today }: Props) {
    const { site } = usePage<SharedProps>().props;
    const saved = first_page.photo;
    const form = useForm<{
        headline: string;
        headline_text: string;
        photo: File | null;
        description: string;
        removes_photo: boolean;
    }>({
        headline: first_page.headline ?? '',
        headline_text: first_page.text ?? '',
        photo: null,
        description: saved?.description ?? '',
        removes_photo: false,
    });
    const { data, setData, errors } = form;
    const picked = usePicture(data.photo);
    // A file field can only be emptied by drawing it again...
    const [round, setRound] = useState(0);
    const usesSaved = saved !== null && !data.removes_photo;
    const photo = picked
        ? { src: picked, alt: data.description }
        : usesSaved
          ? { ...photoSources(saved), alt: data.description }
          : null;

    const removePhoto = () => {
        setData({ ...data, photo: null, description: '', removes_photo: true });
        setRound(round + 1);
    };

    return (
        <PortalLayout
            title="First page of your site"
            actions={
                <>
                    <Button asChild variant="outline">
                        <a href="/">See your site</a>
                    </Button>
                    <Button asChild variant="outline">
                        <Link href="/settings/site">Back to pages</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose">
                This is the first thing travellers see. What you leave empty keeps our words, and the photo of your next
                trip.
            </p>
            <Section title="Preview">
                <ScreenPreview>
                    <SiteHero
                        words={{ headline: data.headline.trim(), text: data.headline_text.trim() }}
                        photo={photo}
                        tours={tours}
                        filters={noFilters}
                        today={today}
                        headlineAs="p"
                    />
                </ScreenPreview>
                <p className="text-sm text-muted-foreground">
                    How it looks on a screen like yours, so open this page on your phone too. Nobody else sees it until
                    you save.
                </p>
            </Section>
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/settings/site/first-page', {
                        preserveScroll: true,
                        onError: focusFirstError,
                        onSuccess: () => {
                            setData((data) => ({ ...data, photo: null, removes_photo: false }));
                            setRound(round + 1);
                        },
                    });
                }}
            >
                <Section title="Words">
                    <Field
                        id="headline"
                        label="Headline"
                        hint="Up to 70 letters. Shorter ones show larger."
                        error={errors.headline}
                    >
                        <Input
                            id="headline"
                            maxLength={70}
                            placeholder={usualHeadline}
                            aria-invalid={errors.headline ? true : undefined}
                            value={data.headline}
                            onChange={(event) => setData('headline', event.target.value)}
                        />
                    </Field>
                    <Field id="headline_text" label="Line under the headline" error={errors.headline_text}>
                        <Textarea
                            id="headline_text"
                            rows={2}
                            maxLength={200}
                            placeholder={usualText(site.name)}
                            aria-invalid={errors.headline_text ? true : undefined}
                            value={data.headline_text}
                            onChange={(event) => setData('headline_text', event.target.value)}
                        />
                    </Field>
                </Section>
                <Section title="Photo">
                    <Field
                        id="photo"
                        label={usesSaved ? 'Use another photo' : 'Add a photo'}
                        hint="JPEG, PNG or WebP, up to 10 MB. A wide one works best, with the most important part in the upper half."
                        error={errors.photo}
                    >
                        <Input
                            key={round}
                            id="photo"
                            type="file"
                            accept={pictureTypes}
                            aria-invalid={errors.photo ? true : undefined}
                            onChange={(event) => {
                                const file = event.target.files?.[0] ?? null;
                                // The old description is about the old photo...
                                setData({
                                    ...data,
                                    photo: file,
                                    description: file || !usesSaved ? '' : saved.description,
                                });
                            }}
                        />
                    </Field>
                    {photo && (
                        <>
                            <Field
                                id="description"
                                label="What it shows"
                                hint="Read aloud to people who can't see it, such as “A boat between two islands”."
                                error={errors.description}
                            >
                                <Input
                                    id="description"
                                    required
                                    maxLength={200}
                                    aria-invalid={errors.description ? true : undefined}
                                    value={data.description}
                                    onChange={(event) => setData('description', event.target.value)}
                                />
                            </Field>
                            <div>
                                <Button type="button" variant="outline" onClick={removePhoto}>
                                    Use the next trip's photo
                                </Button>
                            </div>
                        </>
                    )}
                </Section>
                <SaveBar label="Save first page" processing={form.processing} error={errors.removes_photo} />
            </form>
        </PortalLayout>
    );
}

/** An address for a picked file, so the page can show it before it is sent. */
function usePicture(file: File | null): string | null {
    const [address, setAddress] = useState<string | null>(null);

    useEffect(() => {
        if (!file) {
            return setAddress(null);
        }

        const made = URL.createObjectURL(file);
        setAddress(made);

        return () => URL.revokeObjectURL(made);
    }, [file]);

    return address;
}

/** A part of the site as wide as this screen, made smaller to fit. Nothing in it can be pressed. */
function ScreenPreview({ children }: { children: ReactNode }) {
    const frame = useRef<HTMLDivElement>(null);
    const page = useRef<HTMLDivElement>(null);
    const [{ width, scale, height }, setSize] = useState({ width: 0, scale: 1, height: 0 });

    useEffect(() => {
        const measure = () => {
            if (frame.current && page.current) {
                const width = document.documentElement.clientWidth;
                const scale = frame.current.clientWidth / width;
                setSize({ width, scale, height: page.current.offsetHeight * scale });
            }
        };
        const observer = new ResizeObserver(measure);
        observer.observe(frame.current!);
        observer.observe(page.current!);

        return () => observer.disconnect();
    }, []);

    return (
        <div ref={frame} className="overflow-hidden rounded-lg border bg-white" style={{ height: height || undefined }}>
            <div
                ref={page}
                inert
                className="site origin-top-left py-4"
                style={{ width: width || undefined, transform: `scale(${scale})` }}
            >
                {children}
            </div>
        </div>
    );
}
