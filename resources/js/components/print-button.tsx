import { Printer } from 'lucide-react';
import { Button } from '@/components/ui/button';

/** Opens the browser's own print window, where people can also save the page as a PDF. */
export function PrintButton({ label, prepare }: { label: string; prepare?: () => Promise<unknown> }) {
    async function print() {
        // What doesn't load is left out of the paper...
        await prepare?.().catch(() => undefined);
        window.print();
    }

    return (
        <Button
            type="button"
            variant="outline"
            className="h-11 text-base max-sm:w-11 sm:has-[>svg]:px-5"
            onClick={() => void print()}
        >
            <Printer aria-hidden="true" />
            <span className="max-sm:sr-only">{label}</span>
        </Button>
    );
}
