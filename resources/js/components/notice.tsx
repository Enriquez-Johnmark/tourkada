import type { ReactNode } from 'react';

export function Notice({ children }: { children: ReactNode }) {
    return <p className="rounded-md border bg-card px-3 py-2 text-sm">{children}</p>;
}
