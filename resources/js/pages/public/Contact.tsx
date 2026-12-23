import { Link, useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { telLink } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { SharedProps } from '@/types';

interface Props {
    /** The booking this browser has open. */
    booking_reference: string | null;
    has_conversation: boolean;
}

export default function Contact({ booking_reference, has_conversation }: Props) {
    const { site } = usePage<SharedProps>().props;
    const form = useForm({
        name: '',
        email: '',
        subject: '',
        booking_reference: booking_reference ?? '',
        text: '',
        website: '',
    });
    const { data, setData, errors } = form;

    return (
        <SitePage
            title="Contact us"
            intro={
                site.is_answering
                    ? 'Someone is here now, so you can chat with us.'
                    : 'Ask us anything about a trip or your booking.'
            }
        >
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16">
                <form
                    className="grid max-w-xl gap-6"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/contact', { onError: focusFirstError });
                    }}
                >
                    <Field id="name" label="Your name" error={errors.name}>
                        <Input
                            id="name"
                            className="h-12 text-base"
                            required
                            maxLength={150}
                            autoComplete="name"
                            aria-invalid={errors.name ? true : undefined}
                            value={data.name}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                    </Field>
                    <Field id="email" label="Email address" hint="We send our answer here too." error={errors.email}>
                        <Input
                            id="email"
                            type="email"
                            className="h-12 text-base"
                            required
                            maxLength={255}
                            autoComplete="email"
                            aria-invalid={errors.email ? true : undefined}
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                        />
                    </Field>
                    <Field id="subject" label="What is it about?" error={errors.subject}>
                        <Input
                            id="subject"
                            className="h-12 text-base"
                            required
                            maxLength={150}
                            aria-invalid={errors.subject ? true : undefined}
                            value={data.subject}
                            onChange={(event) => setData('subject', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="booking_reference"
                        label="Booking reference (optional)"
                        hint="If you have booked already."
                        error={errors.booking_reference}
                    >
                        <Input
                            id="booking_reference"
                            className="h-12 text-base uppercase"
                            maxLength={20}
                            autoComplete="off"
                            autoCapitalize="characters"
                            spellCheck={false}
                            aria-invalid={errors.booking_reference ? true : undefined}
                            value={data.booking_reference}
                            onChange={(event) => setData('booking_reference', event.target.value.toUpperCase())}
                        />
                    </Field>
                    <Field id="text" label="Your message" error={errors.text}>
                        <Textarea
                            id="text"
                            className="text-base"
                            rows={6}
                            required
                            maxLength={5000}
                            aria-invalid={errors.text ? true : undefined}
                            value={data.text}
                            onChange={(event) => setData('text', event.target.value)}
                        />
                    </Field>
                    <div hidden>
                        <label htmlFor="website">Leave this empty</label>
                        <input
                            id="website"
                            tabIndex={-1}
                            autoComplete="off"
                            value={data.website}
                            onChange={(event) => setData('website', event.target.value)}
                        />
                    </div>
                    <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                        {form.processing ? 'Sending…' : 'Send message'}
                    </Button>
                </form>
                <aside className="grid content-start gap-8 text-lg">
                    {site.has.questions && (
                        <p>
                            Many answers are in{' '}
                            <Link href="/questions" className="font-medium underline underline-offset-4">
                                Common questions
                            </Link>
                            .
                        </p>
                    )}
                    <section aria-labelledby="wrote" className="grid gap-3 rounded-3xl bg-(--brand-panel) p-6">
                        <h2 id="wrote" className="text-2xl font-bold tracking-tight">
                            Wrote to us before?
                        </h2>
                        <p>Go on in the same conversation, so we know what you asked.</p>
                        <Button asChild variant="outline" className="h-12 w-fit px-5 text-base">
                            <Link href="/conversation">
                                {has_conversation ? 'Open your conversation' : 'Find your conversation'}
                            </Link>
                        </Button>
                    </section>
                    {(site.contact?.phone || site.contact?.email) && (
                        <section aria-labelledby="other" className="grid gap-1">
                            <h2 id="other" className="mb-2 text-2xl font-bold tracking-tight">
                                Other ways to reach us
                            </h2>
                            {site.contact.phone && (
                                <a
                                    href={telLink(site.contact.phone)}
                                    className="flex min-h-11 w-fit items-center underline underline-offset-4"
                                >
                                    {site.contact.phone}
                                </a>
                            )}
                            {site.contact.email && (
                                <a
                                    href={`mailto:${site.contact.email}`}
                                    className="flex min-h-11 w-fit items-center break-all underline underline-offset-4"
                                >
                                    {site.contact.email}
                                </a>
                            )}
                        </section>
                    )}
                </aside>
            </div>
        </SitePage>
    );
}
