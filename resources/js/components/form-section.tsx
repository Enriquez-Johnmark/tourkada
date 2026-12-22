import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';

export function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="grid gap-5 lg:grid-cols-[12rem_1fr]">
            <h2 className="font-semibold">{title}</h2>
            <div className="grid min-w-0 gap-5">{children}</div>
        </section>
    );
}

export function Pair({ children }: { children: ReactNode }) {
    return <div className="grid gap-5 sm:grid-cols-2">{children}</div>;
}

export function SaveBar({ label, processing, error }: { label: string; processing: boolean; error?: string | null }) {
    return (
        <div className="sticky bottom-0 -mx-4 flex items-center gap-3 border-t bg-background px-4 py-3 md:mx-0 md:px-0">
            <Button type="submit" disabled={processing}>
                {label}
            </Button>
            {error && (
                <p role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}
