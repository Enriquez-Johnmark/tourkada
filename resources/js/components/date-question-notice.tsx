import { Link } from '@inertiajs/react';
import { dateText } from '@/components/date-choices';
import { Notice } from '@/components/notice';
import { formatDateTime } from '@/lib/format';
import type { DateQuestion } from '@/types';

/** Says that the guests of a booking still have to choose. Staff can record the answer; agents can't. */
export function DateQuestionNotice({ question, departureId }: { question: DateQuestion; departureId?: number }) {
    return (
        <Notice>
            {question.offer
                ? `Asked to move to ${dateText(question.offer)}, and to answer before ${formatDateTime(question.answer_by)}. `
                : 'The guest still has to choose another date or a full refund. '}
            Cancelling costs nothing until then. Reason: {question.reason}
            {departureId !== undefined && (
                <>
                    {' '}
                    <Link href={`/departures/${departureId}/date-change`} className="underline underline-offset-4">
                        Record the answer
                    </Link>
                </>
            )}
        </Notice>
    );
}
