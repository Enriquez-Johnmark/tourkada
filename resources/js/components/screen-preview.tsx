import { usePage } from '@inertiajs/react';
import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from 'react';
import type { ThemeName } from '@/lib/themes';
import type { SharedProps } from '@/types';

interface Props {
    /** Another theme and color than the saved ones. */
    theme?: ThemeName;
    color?: string;
    children: ReactNode;
}

/** A part of the site as wide as this screen, made smaller to fit. Nothing in it can be pressed. */
export function ScreenPreview({ theme, color, children }: Props) {
    const { site } = usePage<SharedProps>().props;
    const frame = useRef<HTMLDivElement>(null);
    const page = useRef<HTMLDivElement>(null);
    const [{ width, scale, height }, setSize] = useState({ width: 0, scale: 1, height: 0 });

    useEffect(() => {
        const measure = () => {
            if (frame.current && page.current) {
                const width = document.documentElement.clientWidth;
                const scale = frame.current.clientWidth / width;
                setSize({ width, scale, height: page.current.offsetHeight * scale });
            }
        };
        const observer = new ResizeObserver(measure);
        observer.observe(frame.current!);
        observer.observe(page.current!);

        return () => observer.disconnect();
    }, []);

    return (
        <div ref={frame} className="overflow-hidden rounded-lg border bg-white" style={{ height: height || undefined }}>
            <div
                ref={page}
                inert
                data-theme={theme ?? site.theme}
                className="site origin-top-left py-4"
                style={{ ...paint(color), width: width || undefined, transform: `scale(${scale})` }}
            >
                {children}
            </div>
        </div>
    );
}

/** Shows a part of the page in another color than the company's own. */
export function paint(color?: string): CSSProperties {
    return color ? ({ '--primary': color, '--ring': color } as CSSProperties) : {};
}
