import { Plus } from 'lucide-react';
import { PostText } from '@/components/post-text';
import type { Question } from '@/types';

/** `heading` is the level that fits the page. */
export function QuestionList({ questions, heading: Heading = 'h2' }: { questions: Question[]; heading?: 'h2' | 'h3' }) {
    return (
        <div className="max-w-3xl divide-y border-y">
            {questions.map(({ question, answer }, index) => (
                <details key={index} className="group" open={index === 0}>
                    <summary className="flex min-h-16 cursor-pointer list-none items-center justify-between gap-6 rounded-xl py-5 text-xl font-semibold tracking-tight outline-none focus-visible:ring-[3px] focus-visible:ring-ring [&::-webkit-details-marker]:hidden">
                        <Heading className="min-w-0 break-words">{question}</Heading>
                        <Plus
                            aria-hidden="true"
                            className="size-6 shrink-0 transition-transform group-open:rotate-45"
                        />
                    </summary>
                    <div className="pb-7 text-lg">
                        <PostText text={answer} />
                    </div>
                </details>
            ))}
        </div>
    );
}
