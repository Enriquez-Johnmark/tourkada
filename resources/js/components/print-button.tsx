import { cn } from 'cn';
import { Printer } from 'lucide-react';
import { Button } from '@/components/ui/button';

interface Props {
    label: string;
    prepare?: () => Promise<unknown>;
    /** What most people come for, so a phone shows its words too. */
    isMain?: boolean;
}

/** Opens the browser's own print window, where people can also save the page as a PDF. */
export function PrintButton({ label, prepare, isMain = false }: Props) {
    async function print() {
        // What doesn't load is left out of the paper...
        await prepare?.().catch(() => undefined);
        window.print();
    }

    return (
        <Button
            type="button"
            variant="outline"
            className={cn('h-11 text-base sm:has-[>svg]:px-5', isMain ? 'has-[>svg]:px-5' : 'max-sm:w-11')}
            onClick={() => void print()}
        >
            <Printer aria-hidden="true" />
            <span className={isMain ? undefined : 'max-sm:sr-only'}>{label}</span>
        </Button>
    );
}
