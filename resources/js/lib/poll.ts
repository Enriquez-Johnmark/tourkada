import { usePoll } from '@inertiajs/react';
import { useEffect } from 'react';

/** Read these props again every few seconds, but only while someone can see the page. */
export function usePollWhileVisible(seconds: number, only: string[]) {
    const { start, stop } = usePoll(seconds * 1000, { only }, { autoStart: false });

    useEffect(() => {
        const follow = () => (document.visibilityState === 'visible' ? start() : stop());
        follow();
        document.addEventListener('visibilitychange', follow);

        return () => {
            document.removeEventListener('visibilitychange', follow);
            stop();
        };
    }, [start, stop]);
}
