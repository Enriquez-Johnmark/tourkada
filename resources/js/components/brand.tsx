import { usePage } from '@inertiajs/react';
import type { SharedProps } from '@/types';

/** Use the company's color in place of Tourkada's. The server accepts only colors that white text reads well on. */
export function Brand() {
    const color = usePage<Partial<SharedProps>>().props.site?.brand_color;

    return color && /^#[0-9a-f]{6}$/.test(color) ? (
        <style>{`:root { --primary: ${color}; --primary-foreground: #fff; --ring: ${color}; }`}</style>
    ) : null;
}
