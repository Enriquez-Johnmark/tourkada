import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Brand, SiteName } from '@/components/brand';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

export function AuthLayout({ title, description, children }: Props) {
    const { status } = usePage<SharedProps>().props;

    return (
        <main className="flex min-h-svh items-center justify-center p-6">
            <Brand />
            <div className="grid w-full max-w-sm gap-6">
                <p className="font-semibold text-primary">
                    <SiteName />
                </p>
                <div className="grid gap-1">
                    <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                    {description && <p className="text-sm text-muted-foreground">{description}</p>}
                </div>
                {status && (
                    <p role="status" className="rounded-md border bg-card px-3 py-2 text-sm">
                        {status}
                    </p>
                )}
                {children}
            </div>
        </main>
    );
}
