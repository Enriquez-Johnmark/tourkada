import { Share2 } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';

/** Sends this page to friends: through the phone's own menu, or else by copying the link. */
export function ShareButton({ title, label = 'Share this trip' }: { title: string; label?: string }) {
    const [isCopied, setIsCopied] = useState(false);

    async function share() {
        const url = window.location.origin + window.location.pathname;

        try {
            if (navigator.share) {
                await navigator.share({ title, url });
            } else {
                await navigator.clipboard.writeText(url);
                setIsCopied(true);
            }
        } catch {
            // They closed the menu, or the browser doesn't allow it. The address bar still works...
        }
    }

    return (
        <Button type="button" variant="outline" className="h-11 px-5 text-base" onClick={() => void share()}>
            <Share2 aria-hidden="true" />
            <span aria-live="polite">{isCopied ? 'Link copied' : label}</span>
        </Button>
    );
}
