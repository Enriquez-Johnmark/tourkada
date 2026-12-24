import { type ReactNode } from 'react';
import { sectionId } from '@/components/form-section';

/** A long form with a list of its parts beside it. On a phone there is no room, so the parts come one after another. */
export function LongForm({ parts, children }: { parts: string[]; children: ReactNode }) {
    return (
        <div className="grid grid-cols-[minmax(0,1fr)] items-start gap-8 lg:grid-cols-[minmax(0,1fr)_11rem]">
            <div className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-5">{children}</div>
            <nav aria-label="Parts of this form" className="sticky top-8 hidden lg:block">
                <p className="px-3 pb-1 text-sm font-medium">On this page</p>
                <ul>
                    {parts.map((part) => (
                        <li key={part}>
                            <a
                                href={`#${sectionId(part)}`}
                                className="flex min-h-9 items-center rounded-md px-3 py-1.5 text-sm leading-snug text-muted-foreground outline-none hover:bg-accent hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
                            >
                                {part}
                            </a>
                        </li>
                    ))}
                </ul>
            </nav>
        </div>
    );
}
