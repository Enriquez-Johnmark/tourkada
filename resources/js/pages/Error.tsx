import { Brand } from '@/components/brand';
import { Button } from '@/components/ui/button';

interface Props {
    error: { status: number; message: string };
}

const messages: Record<number, string> = {
    403: "You don't have access to this page, or the link has expired. If you were invited, ask an Admin to send a new invitation.",
    404: "This page doesn't exist. Check the address, or it may have been moved or deleted.",
};

export default function ErrorPage({ error }: Props) {
    return (
        <main className="flex min-h-svh items-center justify-center p-6">
            <Brand />
            <div className="grid max-w-md justify-items-start gap-4">
                <p className="text-sm font-medium text-primary">Error {error.status}</p>
                <h1 className="text-lg">{messages[error.status] ?? error.message}</h1>
                <Button asChild variant="outline">
                    {/* A plain link, because an unknown company's address leads to another site. */}
                    <a href="/">Go to the start page</a>
                </Button>
            </div>
        </main>
    );
}
