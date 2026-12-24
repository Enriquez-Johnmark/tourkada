import { useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

/** A link for staff to send in a chat of their own. */
export function CopyLink({ link, label }: { link: string; label: string }) {
    const [isCopied, setIsCopied] = useState(false);
    const field = useRef<HTMLInputElement>(null);

    return (
        <>
            <div className="flex flex-wrap gap-2">
                <Input
                    ref={field}
                    readOnly
                    aria-label={label}
                    className="max-w-xl min-w-0 flex-1 basis-64"
                    value={link}
                    onFocus={(event) => event.target.select()}
                />
                <Button
                    type="button"
                    variant="outline"
                    onClick={() =>
                        void navigator.clipboard.writeText(link).then(
                            () => setIsCopied(true),
                            // The browser refused, so they copy the selected text themselves...
                            () => field.current?.focus(),
                        )
                    }
                >
                    {isCopied ? 'Copied' : 'Copy'}
                </Button>
            </div>
            <p role="status" className="sr-only">
                {isCopied && 'The link is copied.'}
            </p>
        </>
    );
}
