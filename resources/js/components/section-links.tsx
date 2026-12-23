import { useEffect, useRef, useState } from 'react';
import { cn } from 'cn';

export interface SectionLink {
    /** Of the section's heading. */
    id: string;
    label: string;
}

/** The lower edge of the links when they stay at the top, plus some air. Headings have `scroll-mt-36` to match. */
const TOP = 160;

/** Links to the parts of a long page. They stay under the site's bar, and say which part is on the screen. */
export function SectionLinks({ links }: { links: SectionLink[] }) {
    const list = useRef<HTMLUListElement>(null);
    const [current, setCurrent] = useState<string | null>(null);
    const ids = links.map(({ id }) => id).join(' ');

    useEffect(() => {
        const headings = ids.split(' ').flatMap((id) => document.getElementById(id) ?? []);
        let frame = 0;

        const update = () => {
            frame = 0;
            const passed = headings.filter((heading) => heading.getBoundingClientRect().top <= TOP);
            setCurrent(passed.at(-1)?.id ?? null);
        };
        const onScroll = () => {
            frame ||= requestAnimationFrame(update);
        };

        update();
        window.addEventListener('scroll', onScroll, { passive: true });
        window.addEventListener('resize', onScroll);

        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('scroll', onScroll);
            window.removeEventListener('resize', onScroll);
        };
    }, [ids]);

    // On a phone the row is wider than the screen, so it follows along...
    useEffect(() => {
        const link = list.current?.querySelector<HTMLElement>('[aria-current]');

        if (list.current) {
            list.current.scrollLeft = link ? link.offsetLeft - (list.current.clientWidth - link.offsetWidth) / 2 : 0;
        }
    }, [current]);

    return (
        <nav
            aria-label="On this page"
            className="top-18 z-20 -mx-5 min-w-0 border-b bg-background sm:-mx-8 tall:sticky print:hidden"
        >
            <ul ref={list} className="relative flex gap-6 overflow-x-auto px-5 [scrollbar-width:none] sm:gap-8 sm:px-8">
                {links.map(({ id, label }) => (
                    <li key={id} className="shrink-0">
                        <a
                            href={`#${id}`}
                            aria-current={id === current ? 'location' : undefined}
                            className={cn(
                                'flex h-14 items-center border-y-3 border-transparent font-medium outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring focus-visible:ring-inset',
                                id === current ? 'border-b-primary text-foreground' : 'text-muted-foreground',
                            )}
                        >
                            {label}
                        </a>
                    </li>
                ))}
            </ul>
        </nav>
    );
}
