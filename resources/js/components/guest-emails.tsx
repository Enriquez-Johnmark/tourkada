import { router } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { formatDateTime } from '@/lib/format';
import type { GuestEmail } from '@/types';

const statusNames: Record<GuestEmail['status'], string> = {
    queued: 'On its way',
    sent: 'Sent',
    failed: 'Not delivered',
    skipped: 'Not needed',
};

/** What guests were told, with a button to try a failed one again. */
export function GuestEmails<Email extends GuestEmail>({
    emails,
    about,
}: {
    emails: Email[];
    /** Which booking it was about, on a page with several. */
    about?: (email: Email) => ReactNode;
}) {
    return (
        <ul className="divide-y rounded-lg border bg-card">
            {emails.map((email) => (
                <li
                    key={email.id}
                    className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                >
                    <div className="grid min-w-0 gap-1">
                        <p className="flex flex-wrap items-center gap-2">
                            <span className="font-medium break-words">{email.subject}</span>
                            <Badge variant={email.status === 'failed' ? 'destructive' : 'secondary'}>
                                {statusNames[email.status]}
                            </Badge>
                        </p>
                        {about?.(email)}
                        <p className="break-all text-muted-foreground">To {email.recipient}</p>
                        <p className="text-muted-foreground">
                            {formatDateTime(email.sent_at ?? email.created_at)}, by {email.author ?? 'the server'}
                        </p>
                        <details>
                            <summary className="w-fit cursor-pointer text-muted-foreground hover:text-foreground">
                                Message
                            </summary>
                            <p className="mt-2 break-words whitespace-pre-wrap">{email.message}</p>
                        </details>
                    </div>
                    {email.status === 'failed' && (
                        <Button
                            type="button"
                            variant="outline"
                            aria-label={`Send again: ${email.subject}`}
                            onClick={() => router.post(`/emails/${email.id}/retry`, {}, { preserveScroll: true })}
                        >
                            Send again
                        </Button>
                    )}
                </li>
            ))}
        </ul>
    );
}
