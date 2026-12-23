import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { FieldError } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import type { SharedProps } from '@/types';

interface Props {
    /** Null for someone who stopped the news, or never answered. */
    is_confirmed: boolean | null;
}

/** Where a link in an email leads: to say yes to the news, or to stop it. */
export default function MyNews({ is_confirmed }: Props) {
    const { site, errors } = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const [isSending, setIsSending] = useState(false);
    const options = {
        preserveScroll: true,
        onStart: () => setIsSending(true),
        onFinish: () => setIsSending(false),
    };
    const answer = (method: 'post' | 'delete') => router[method](window.location.href, {}, options);

    return (
        <SitePage
            title={
                is_confirmed === null
                    ? 'You get no news from us'
                    : is_confirmed
                      ? 'You get our news'
                      : `Do you want news from ${site.name}?`
            }
        >
            <div role="status" className="mx-auto grid max-w-7xl gap-6 px-5 pt-8 text-lg sm:px-8">
                {is_confirmed === null && (
                    <>
                        <p className="max-w-prose">We don't have your address for it any more.</p>
                        {site.has.news && (
                            <Link href="/news" className="w-fit underline underline-offset-4">
                                Get the news again
                            </Link>
                        )}
                    </>
                )}
                {is_confirmed === false && (
                    <>
                        <p className="max-w-prose">New trips and offers, now and then. You can stop them any time.</p>
                        <Button
                            className="h-12 w-fit px-6 text-base"
                            disabled={isSending}
                            onClick={() => answer('post')}
                        >
                            Yes, send me news
                        </Button>
                    </>
                )}
                {is_confirmed && (
                    <>
                        <p className="max-w-prose">
                            We write now and then about new trips and offers. Emails about your bookings still come if
                            you stop this.
                        </p>
                        <Button
                            variant="outline"
                            className="h-12 w-fit px-6 text-base"
                            disabled={isSending}
                            onClick={() => answer('delete')}
                        >
                            Stop these emails
                        </Button>
                    </>
                )}
                <FieldError message={errors.status} />
            </div>
        </SitePage>
    );
}
