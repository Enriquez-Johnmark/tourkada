import { Link } from '@inertiajs/react';
import { cn } from 'cn';

interface Props {
    label: string;
    current: string | null;
    options: { value: string | null; label: string }[];
    href: (value: string | null) => string;
}

export function FilterTabs({ label, current, options, href }: Props) {
    return (
        <nav aria-label={label} className="flex flex-wrap gap-1">
            {options.map((option) => (
                <Link
                    key={option.label}
                    href={href(option.value)}
                    aria-current={option.value === current ? 'page' : undefined}
                    className={cn(
                        'rounded-md px-3 py-1.5 text-sm text-muted-foreground hover:bg-accent hover:text-foreground',
                        option.value === current && 'bg-secondary font-medium text-foreground',
                    )}
                >
                    {option.label}
                </Link>
            ))}
        </nav>
    );
}
