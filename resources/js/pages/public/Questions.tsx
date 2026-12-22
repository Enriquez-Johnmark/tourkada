import { Link, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { PostText } from '@/components/post-text';
import { SitePage } from '@/components/site-page';
import type { Question, SharedProps } from '@/types';

export default function Questions({ questions }: { questions: Question[] }) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SitePage title="Common questions" intro="What guests often ask before a trip.">
            <div className="mx-auto max-w-7xl px-5 pt-10 sm:px-8">
                <div className="max-w-3xl divide-y border-y">
                    {questions.map(({ question, answer }, index) => (
                        <details key={index} className="group" open={index === 0}>
                            <summary className="flex min-h-16 cursor-pointer list-none items-center justify-between gap-6 rounded-xl py-5 text-xl font-semibold tracking-tight outline-none focus-visible:ring-[3px] focus-visible:ring-ring [&::-webkit-details-marker]:hidden">
                                <h2 className="min-w-0 break-words">{question}</h2>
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
                <p className="pt-10 text-lg">
                    Not here?{' '}
                    <Link href="/contact" className="font-medium underline underline-offset-4">
                        {site.is_answering ? 'Chat with us' : 'Ask us'}
                    </Link>
                    .
                </p>
            </div>
        </SitePage>
    );
}
