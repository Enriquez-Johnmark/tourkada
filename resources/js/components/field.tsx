import type { ReactNode } from 'react';
import { Label } from '@/components/ui/label';

interface Props {
    id: string;
    label: string;
    hint?: string;
    error?: string;
    children: ReactNode;
}

export function Field({ id, label, hint, error, children }: Props) {
    return (
        <div className="grid content-start gap-2">
            <Label htmlFor={id}>{label}</Label>
            {children}
            {hint && !error && <p className="max-w-prose text-sm text-muted-foreground">{hint}</p>}
            <FieldError message={error} />
        </div>
    );
}

export function FieldError({ message }: { message?: string }) {
    return message ? (
        <p role="alert" className="text-sm font-medium text-destructive">
            {message}
        </p>
    ) : null;
}
