import { Link } from '@inertiajs/react';
import { type ReactNode, type RefObject, useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';

/** What is true now, a line for each fact. Each opens its own form only when someone wants to change it. */
export function ChangeList({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="min-w-0 rounded-lg border bg-card">
            <h2 className="px-4 pt-4 pb-1 text-lg font-semibold tracking-tight sm:px-6 sm:pt-5">{title}</h2>
            <div className="divide-y">{children}</div>
        </section>
    );
}

interface RowProps {
    title: string;
    /** What it is now. */
    value: ReactNode;
    /** The word on the button. Nothing to change means no button. */
    action?: string | null;
    /** Where it changes, when that is another page. */
    link?: { href: string; label: string };
    /** The form. Call `close` when it is saved or cancelled. */
    children?: (close: () => void) => ReactNode;
}

export function ChangeRow({ title, value, action = 'Change', link, children }: RowProps) {
    const [isOpen, setIsOpen] = useState(false);
    const form = useRef<HTMLDivElement>(null);
    const button = useRef<HTMLButtonElement>(null);
    useFocusFollows(isOpen, form, button);

    return (
        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-4 px-4 py-4 sm:px-6">
            <div className="grid min-w-0 gap-x-4 gap-y-1 sm:grid-cols-[9rem_minmax(0,1fr)] sm:items-baseline">
                <h3 className="text-sm text-muted-foreground">{title}</h3>
                <div className="min-w-0 font-medium break-words">{value}</div>
            </div>
            {children && action && !isOpen && (
                <Button ref={button} type="button" variant="outline" onClick={() => setIsOpen(true)}>
                    {action} <span className="sr-only">{title.toLowerCase()}</span>
                </Button>
            )}
            {link && (
                <Button asChild variant="outline">
                    <Link href={link.href}>{link.label}</Link>
                </Button>
            )}
            {isOpen && (
                <div ref={form} className="col-span-2 border-t pt-5">
                    {children?.(() => setIsOpen(false))}
                </div>
            )}
        </div>
    );
}

interface PanelProps {
    title: string;
    /** What is known now. Nothing for what nobody filled in yet. */
    facts: [label: string, value: ReactNode][];
    children: (close: () => void) => ReactNode;
}

/** Facts that change together in one form, which opens when someone wants to change them. */
export function ChangePanel({ title, facts, children }: PanelProps) {
    const [isOpen, setIsOpen] = useState(false);
    const form = useRef<HTMLDivElement>(null);
    const button = useRef<HTMLButtonElement>(null);
    useFocusFollows(isOpen, form, button);

    return (
        <section className="grid min-w-0 gap-5 rounded-lg border bg-card p-4 sm:p-6">
            <div className="flex min-h-10 flex-wrap items-center justify-between gap-3">
                <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
                {!isOpen && (
                    <Button ref={button} type="button" variant="outline" onClick={() => setIsOpen(true)}>
                        Change <span className="sr-only">{title.toLowerCase()}</span>
                    </Button>
                )}
            </div>
            {isOpen ? (
                <div ref={form}>{children(() => setIsOpen(false))}</div>
            ) : (
                <dl className="grid gap-x-4 gap-y-3 sm:grid-cols-[11rem_minmax(0,1fr)]">
                    {facts.map(([label, value]) => (
                        <div key={label} className="grid gap-x-4 sm:col-span-2 sm:grid-cols-subgrid sm:items-baseline">
                            <dt className="text-sm text-muted-foreground">{label}</dt>
                            <dd className="min-w-0 break-words whitespace-pre-wrap">
                                {value || <span className="text-muted-foreground">Nothing yet</span>}
                            </dd>
                        </div>
                    ))}
                </dl>
            )}
        </section>
    );
}

/** The keyboard goes into a form that opens, and back to its button when it closes. */
function useFocusFollows(isOpen: boolean, form: RefObject<HTMLElement | null>, button: RefObject<HTMLElement | null>) {
    const wasOpen = useRef(false);

    useEffect(() => {
        if (isOpen) {
            form.current?.querySelector<HTMLElement>('input, select, textarea, button')?.focus();
        } else if (wasOpen.current) {
            button.current?.focus();
        }

        wasOpen.current = isOpen;
    }, [isOpen, form, button]);
}

/** Says that nothing was chosen yet. */
export function Empty({ children }: { children: ReactNode }) {
    return <span className="font-normal text-muted-foreground">{children}</span>;
}

interface ButtonsProps {
    label: string;
    processing: boolean;
    onCancel: () => void;
}

/** Saves or leaves a form that was opened in a list of facts. */
export function ChangeButtons({ label, processing, onCancel }: ButtonsProps) {
    return (
        <div className="flex flex-wrap gap-2">
            <Button type="submit" disabled={processing}>
                {processing ? 'Saving…' : label}
            </Button>
            <Button type="button" variant="ghost" onClick={onCancel}>
                Cancel
            </Button>
        </div>
    );
}
