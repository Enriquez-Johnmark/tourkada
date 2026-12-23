import { ConfirmButton } from '@/components/confirm-button';
import { Pagination } from '@/components/pagination';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, telLink } from '@/lib/format';
import type { Paginated } from '@/types';

interface DemonstrationRequest {
    id: number;
    name: string;
    company: string;
    email: string;
    phone: string | null;
    message: string | null;
    created_at: string;
}

export default function Demonstrations({
    requests,
    kept_days,
}: {
    requests: Paginated<DemonstrationRequest>;
    kept_days: number;
}) {
    return (
        <PortalLayout title="Requests for a demonstration">
            <p className="max-w-prose">
                From the form on our own website. Delete one when you are done with it. After {kept_days} days, it is
                deleted by itself.
            </p>
            {requests.data.length === 0 ? (
                <p className="text-muted-foreground">Nobody asks for a demonstration now.</p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {requests.data.map(({ id, name, company, email, phone, message, created_at }) => (
                        <li key={id} className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3 px-4 py-4">
                            <div className="grid min-w-0 max-w-prose gap-1 break-words">
                                <h2 className="font-semibold">{company}</h2>
                                <p>{name}</p>
                                <p className="flex flex-wrap gap-x-4 text-sm">
                                    <a
                                        href={`mailto:${email}`}
                                        className="flex min-h-11 items-center break-all underline underline-offset-4"
                                    >
                                        {email}
                                    </a>
                                    {phone && (
                                        <a
                                            href={telLink(phone)}
                                            className="flex min-h-11 items-center underline underline-offset-4"
                                        >
                                            {phone}
                                        </a>
                                    )}
                                </p>
                                {message && <p className="whitespace-pre-line">{message}</p>}
                                <p className="text-sm text-muted-foreground">{formatDateTime(created_at)}</p>
                            </div>
                            <ConfirmButton
                                label="Delete"
                                title={`Delete the request of ${company}?`}
                                description="Their name, address and message are gone for good."
                                href={`/demonstrations/${id}`}
                                method="delete"
                            />
                        </li>
                    ))}
                </ul>
            )}
            <Pagination page={requests} />
        </PortalLayout>
    );
}
