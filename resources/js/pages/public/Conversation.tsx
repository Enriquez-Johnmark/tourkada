import { router, useForm, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { formatDateTime } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { usePollWhileVisible } from '@/lib/poll';
import type { Message, SharedProps } from '@/types';

interface Props {
    reference: string;
    subject: string;
    email: string;
    status: 'open' | 'resolved';
    messages: Message[];
}

export default function Conversation({ reference, subject, email, status, messages }: Props) {
    const { site } = usePage<SharedProps>().props;
    const form = useForm({ text: '' });
    usePollWhileVisible(6, ['messages', 'status', 'site']);

    return (
        <SitePage title={subject} intro={`Conversation ${reference}`} back={{ href: '/contact', label: 'Contact us' }}>
            <div className="mx-auto grid max-w-7xl gap-14 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16">
                <div className="grid min-w-0 content-start gap-8">
                    <div role="log" aria-label="Messages">
                        <ol className="grid gap-5">
                            {messages.map((message) => (
                                <li
                                    key={message.id}
                                    className={cn(
                                        'grid w-fit max-w-[min(100%,34rem)] gap-1 rounded-lg px-5 py-4',
                                        message.kind === 'customer' ? 'justify-self-end bg-(--brand-tint)' : 'border',
                                    )}
                                >
                                    <p className="flex flex-wrap items-baseline gap-x-3">
                                        <span className="font-bold">
                                            {message.kind === 'customer' ? 'You' : site.name}
                                        </span>
                                        <span className="text-sm">{formatDateTime(message.created_at)}</span>
                                    </p>
                                    <p className="text-lg break-words whitespace-pre-wrap">{message.body}</p>
                                </li>
                            ))}
                        </ol>
                    </div>
                    <form
                        className="grid gap-4"
                        onSubmit={(event) => {
                            event.preventDefault();
                            form.put('/conversation', {
                                preserveScroll: true,
                                onSuccess: () => form.reset(),
                                onError: focusFirstError,
                            });
                        }}
                    >
                        {status === 'resolved' && (
                            <p className="text-lg">
                                We think this is settled. Write again and we look at it once more.
                            </p>
                        )}
                        <Field id="text" label="Your message" error={form.errors.text}>
                            <Textarea
                                id="text"
                                className="text-base"
                                rows={4}
                                required
                                maxLength={5000}
                                aria-invalid={form.errors.text ? true : undefined}
                                value={form.data.text}
                                onChange={(event) => form.setData('text', event.target.value)}
                            />
                        </Field>
                        <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                            {form.processing ? 'Sending…' : 'Send message'}
                        </Button>
                    </form>
                </div>
                <aside className="grid content-start gap-6">
                    <section aria-labelledby="when" className="grid gap-3 rounded-3xl bg-(--brand-panel) p-6">
                        <h2 id="when" className="text-2xl font-bold tracking-tight">
                            {site.is_answering ? 'Someone is here now' : "We'll email you"}
                        </h2>
                        <p>
                            {site.is_answering
                                ? 'Keep this page open, and the answer shows up here.'
                                : 'Nobody is at the desk right now.'}{' '}
                            If you leave, our answer goes to <strong className="break-all">{email}</strong>.
                        </p>
                    </section>
                    <Button
                        variant="outline"
                        className="h-11 w-fit text-base"
                        onClick={() => router.delete('/conversation')}
                    >
                        Close this conversation
                    </Button>
                </aside>
            </div>
        </SitePage>
    );
}
