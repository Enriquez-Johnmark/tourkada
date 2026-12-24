import { ConfirmButton } from '@/components/confirm-button';
import { ReasonButton } from '@/components/reason-button';
import { Badge } from '@/components/ui/badge';
import { formatDay, formatPesos, formatTime } from '@/lib/format';
import type { MoveRequest } from '@/types';

interface Props {
    requests: MoveRequest[];
    /** What the booking costs now. */
    total: number;
    canApprove: boolean;
}

const statusNames = { pending: 'Waiting', approved: 'Moved', refused: 'Refused', withdrawn: 'Withdrawn' };

/** The other dates a customer asked for, and what came of it. */
export function MoveRequests({ requests, total, canApprove }: Props) {
    return (
        <section className="grid gap-3">
            <h2 className="font-semibold">Requests for another date</h2>
            <ul className="divide-y rounded-lg border bg-card">
                {requests.map((request) => (
                    <li
                        key={request.id}
                        className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                    >
                        <div className="grid min-w-0 gap-1">
                            <p className="flex flex-wrap items-center gap-2">
                                <span className="font-medium">
                                    The customer asked on {formatDay(request.asked_on)} for{' '}
                                    {formatDay(request.departs_on)},{' '}
                                    {formatTime(request.departure_time, request.time_zone)}
                                </span>
                                <Badge variant={request.status === 'pending' ? 'outline' : 'secondary'}>
                                    {statusNames[request.status]}
                                </Badge>
                            </p>
                            {request.status === 'pending' && <p>{priceText(total, request.total_centavos)}</p>}
                            {request.note && (
                                <p className="break-words whitespace-pre-line text-muted-foreground">
                                    Note: {request.note}
                                </p>
                            )}
                            {request.refusal_reason && (
                                <p className="break-words">Refused because: {request.refusal_reason}</p>
                            )}
                        </div>
                        {request.status === 'pending' && (
                            <div className="flex flex-wrap gap-2">
                                {canApprove && (
                                    <ConfirmButton
                                        label="Approve"
                                        title={`Move this booking to ${formatDay(request.departs_on)}?`}
                                        description={`${priceText(total, request.total_centavos)} The customer gets an email with the new details.`}
                                        href={`/move-requests/${request.id}/approval`}
                                    />
                                )}
                                <ReasonButton
                                    label="Refuse"
                                    title="Refuse this date?"
                                    description="The booking stays as it is."
                                    hint="The customer gets this by email."
                                    keep="Go back"
                                    href={`/move-requests/${request.id}/refusal`}
                                />
                            </div>
                        )}
                    </li>
                ))}
            </ul>
        </section>
    );
}

function priceText(now: number, later: number): string {
    return now === later
        ? `The total stays ${formatPesos(now)}.`
        : `The total changes from ${formatPesos(now)} to ${formatPesos(later)}.`;
}
