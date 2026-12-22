import type { ReactNode } from 'react';

interface Props {
    /** Choices with the same name belong together. */
    name: string;
    checked: boolean;
    disabled?: boolean;
    onSelect: () => void;
    title: string;
    children?: ReactNode;
}

export function RadioChoice({ name, checked, disabled, onSelect, title, children }: Props) {
    return (
        <label className="flex min-h-11 items-start gap-3 py-2 text-sm has-disabled:text-muted-foreground">
            <input
                type="radio"
                name={name}
                className="mt-0.5 size-4 shrink-0 accent-primary"
                checked={checked}
                disabled={disabled}
                onChange={onSelect}
            />
            <span>
                <span className="block font-medium">{title}</span>
                {children && <span className="text-muted-foreground">{children}</span>}
            </span>
        </label>
    );
}
