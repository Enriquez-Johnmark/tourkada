import { router } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface Props {
    href: string;
    search: string;
    label: string;
    filters?: Record<string, string>;
}

export function SearchForm({ href, search, label, filters = {} }: Props) {
    const [text, setText] = useState(search);

    return (
        <form
            role="search"
            className="flex w-full gap-2 sm:max-w-sm"
            onSubmit={(event) => {
                event.preventDefault();
                router.get(href, text ? { ...filters, search: text } : filters, { preserveState: true });
            }}
        >
            <Input
                type="search"
                aria-label={label}
                placeholder={label}
                value={text}
                onChange={(event) => setText(event.target.value)}
            />
            <Button type="submit" variant="outline" size="icon" aria-label="Search">
                <Search />
            </Button>
        </form>
    );
}
