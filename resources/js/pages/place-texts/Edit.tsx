import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { SaveBar, Section } from '@/components/form-section';
import { MarkdownField } from '@/components/markdown-field';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { PlaceText } from '@/types';

export default function Edit({ place }: { place: PlaceText }) {
    const form = useForm({ body: place.body ?? '' });
    const [isPreview, setIsPreview] = useState(false);

    return (
        <PortalLayout
            title={`About ${place.name}`}
            actions={
                <>
                    {place.has_page && (
                        <Button asChild variant="outline">
                            <a href={`/places/${place.slug}`}>See the page</a>
                        </Button>
                    )}
                    <Button asChild variant="outline">
                        <Link href="/settings/site/places">Back to places</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose">
                {place.has_page
                    ? `Travellers read this on the page of ${place.name}, above your trips. Leave it empty to show only the trips.`
                    : `No published trip goes to ${place.name} now, so nobody can read this yet. It shows once you publish one.`}
            </p>
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/settings/site/places/${place.slug}`, {
                        onError: () => {
                            setIsPreview(false);
                            focusFirstError();
                        },
                    });
                }}
            >
                <Section title="Introduction">
                    <MarkdownField
                        id="body"
                        label="Text"
                        rows={8}
                        maxLength={2000}
                        value={form.data.body}
                        onChange={(body) => form.setData('body', body)}
                        error={form.errors.body}
                        isPreview={isPreview}
                        onPreview={setIsPreview}
                    />
                </Section>
                <SaveBar label="Save text" processing={form.processing} />
            </form>
        </PortalLayout>
    );
}
