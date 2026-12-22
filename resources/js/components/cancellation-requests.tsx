import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { formatDay, formatPesos } from '@/lib/format';
import type { CancellationRequest } from '@/types';

interface Props {
    requests: CancellationRequest[];
    /** The buttons under a request that waits for an answer. */
    actions: (request: CancellationRequest) => ReactNode;
}

const statusNames = { pending: 'Waiting', accepted: 'Cancelled', dismissed: 'Dismissed', withdrawn: 'Withdrawn' };

/** Who asked to cancel, for whom, and what came of it. */
export function CancellationRequests({ requests, actions }: Props) {
    return (
        <section className="grid gap-3">
            <h2 className="font-semibold">Requests to cancel</h2>
            <ul className="divide-y rounded-lg border bg-card">
                {requests.map((request) => (
                    <li
                        key={request.id}
                        className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                    >
                        <div className="grid min-w-0 gap-1">
                            <p className="flex flex-wrap items-center gap-2">
                                <span className="font-medium">
                                    {request.requester ?? 'The guest'} asked on {formatDay(request.asked_on)}
                                </span>
                                <Badge variant={request.status === 'pending' ? 'outline' : 'secondary'}>
                                    {statusNames[request.status]}
                                </Badge>
                            </p>
                            {request.status === 'pending' && (
                                <p>
                                    To cancel {request.is_everyone ? 'the whole booking' : request.guests.join(', ')}.
                                    Cancellation fee {formatPesos(request.fee_centavos)}
                                </p>
                            )}
                            <p className="break-words text-muted-foreground">Reason: {request.reason}</p>
                            {request.dismissal_reason && (
                                <p className="break-words">Dismissed because: {request.dismissal_reason}</p>
                            )}
                        </div>
                        {request.status === 'pending' && <div className="flex flex-wrap gap-2">{actions(request)}</div>}
                    </li>
                ))}
            </ul>
        </section>
    );
}
