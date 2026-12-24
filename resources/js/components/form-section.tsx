import { Link, router } from '@inertiajs/react';
import { createContext, type ReactNode, useContext, useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { toSlug } from '@/lib/forms';

/** Where the page came from. The layout says it once, and "Cancel" goes there too. */
export const BackTo = createContext<string | null>(null);

interface SectionProps {
    title: string;
    /** What this part is for, in a sentence. */
    hint?: ReactNode;
    children: ReactNode;
}

/** The address of a part on its page, for the list beside a long form. */
export const sectionId = (title: string) => `part-${toSlug(title)}`;

/** One part of a form: a white panel with its title right above the fields. */
export function Section({ title, hint, children }: SectionProps) {
    return (
        <section
            id={sectionId(title)}
            className="grid min-w-0 scroll-mt-6 grid-cols-[minmax(0,1fr)] gap-5 rounded-lg border bg-card p-4 sm:p-6"
        >
            <div className="grid gap-1">
                <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
                {hint && <p className="max-w-prose text-sm text-muted-foreground">{hint}</p>}
            </div>
            {children}
        </section>
    );
}

export function Pair({ children }: { children: ReactNode }) {
    return <div className="grid gap-5 sm:grid-cols-2">{children}</div>;
}

interface SaveBarProps {
    label: string;
    processing: boolean;
    error?: string | null;
    /** Someone typed something that isn't saved yet. */
    isDirty?: boolean;
}

/** Stays at the bottom of the screen, so saving is never a search. */
export function SaveBar({ label, processing, error, isDirty = false }: SaveBarProps) {
    const back = useContext(BackTo);
    useLeaveWarning(isDirty && !processing);

    return (
        <div className="sticky bottom-0 z-10 -mx-4 flex flex-wrap items-center gap-x-4 gap-y-2 border-t bg-card px-4 py-3 sm:mx-0 sm:rounded-t-lg sm:border-x sm:px-6">
            <Button type="submit" disabled={processing}>
                {processing ? 'Saving…' : label}
            </Button>
            {back && (
                <Button asChild variant="ghost">
                    <Link href={back}>Cancel</Link>
                </Button>
            )}
            {error ? (
                <p role="alert" className="text-sm font-medium text-destructive">
                    {error}
                </p>
            ) : (
                <p role="status" className="text-sm text-muted-foreground">
                    {isDirty && 'You have changes that aren’t saved.'}
                </p>
            )}
        </div>
    );
}

/** Asks before someone loses what they typed, by a link or by closing the page. */
function useLeaveWarning(isActive: boolean) {
    useEffect(() => {
        if (!isActive) {
            return;
        }

        const onClose = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', onClose);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves = visit.method === 'get' && visit.url.pathname !== window.location.pathname;

            return leaves && !visit.prefetch ? window.confirm('Leave without saving your changes?') : undefined;
        });

        return () => {
            window.removeEventListener('beforeunload', onClose);
            stop();
        };
    }, [isActive]);
}
