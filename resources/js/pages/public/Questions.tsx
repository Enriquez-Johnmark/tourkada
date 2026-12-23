import { Link, usePage } from '@inertiajs/react';
import { QuestionList } from '@/components/question-list';
import { SitePage } from '@/components/site-page';
import type { Question, SharedProps } from '@/types';

export default function Questions({ questions }: { questions: Question[] }) {
    const { site } = usePage<SharedProps>().props;

    return (
        <SitePage title="Common questions" intro="What guests often ask before a trip.">
            <div className="mx-auto max-w-7xl px-5 pt-10 sm:px-8">
                <QuestionList questions={questions} />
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
