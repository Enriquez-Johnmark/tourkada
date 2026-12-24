import { ChevronDown } from 'lucide-react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

interface Props {
    title: string;
    /** What is inside, so nobody has to open it to know. */
    summary?: string;
    startsOpen?: boolean;
    /** The server found a mistake inside. */
    hasError?: boolean;
    children: ReactNode;
}

/** A part of a form that opens when someone needs it. A mistake inside opens it too. */
export function Fold({ title, summary, startsOpen = false, hasError = false, children }: Props) {
    const fold = useRef<HTMLDetailsElement>(null);
    const [isOpenAtFirst] = useState(startsOpen);

    useEffect(() => {
        if (hasError && fold.current) {
            fold.current.open = true;
        }
    }, [hasError]);

    return (
        <details
            ref={fold}
            open={isOpenAtFirst}
            className="group rounded-md border"
            onInvalidCapture={(event) => {
                event.currentTarget.open = true;
            }}
        >
            <summary className="flex min-h-12 cursor-pointer list-none items-center gap-3 rounded-md px-4 py-3 outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 [&::-webkit-details-marker]:hidden">
                <span className="min-w-0 flex-1 text-sm">
                    <span className="font-medium">{title}</span>{' '}
                    {summary && <span className="wrap-break-word ml-1.5 text-muted-foreground">{summary}</span>}
                </span>
                <ChevronDown
                    aria-hidden
                    className="size-5 shrink-0 text-muted-foreground transition-transform group-open:rotate-180 motion-reduce:transition-none"
                />
            </summary>
            <div className="grid grid-cols-[minmax(0,1fr)] gap-5 border-t p-4">{children}</div>
        </details>
    );
}

/** Folded parts that belong together. */
export function FoldList({ children }: { children: ReactNode }) {
    return <div className="grid grid-cols-[minmax(0,1fr)] gap-2 empty:hidden">{children}</div>;
}
