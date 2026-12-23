import { router } from '@inertiajs/react';
import { useState } from 'react';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { formatPesos } from '@/lib/format';

interface Props {
    reference: string;
    title: string;
    amount_centavos: number;
}

/** Stands in for a provider's page where no real money may move. */
export default function PracticePayment({ reference, title, amount_centavos }: Props) {
    const [isLeaving, setLeaving] = useState(false);
    const leave = (pays: boolean) =>
        router.post(
            `/practice-payment/${reference}`,
            { pays },
            { onStart: () => setLeaving(true), onFinish: () => setLeaving(false) },
        );

    return (
        <SitePage title="Practice payment" intro="This only pretends. No money moves.">
            <div className="mx-auto grid max-w-7xl gap-8 px-5 pt-10 text-lg sm:px-8">
                <div className="grid max-w-md gap-1 rounded-3xl bg-(--brand-panel) p-6">
                    <p>{title}</p>
                    <p className="text-3xl font-bold tabular-nums">{formatPesos(amount_centavos)}</p>
                </div>
                <div className="flex flex-wrap gap-3">
                    <Button
                        type="button"
                        className="h-14 px-7 text-base font-semibold"
                        disabled={isLeaving}
                        onClick={() => leave(true)}
                    >
                        Pretend to pay
                    </Button>
                    <Button
                        type="button"
                        variant="outline"
                        className="h-14 px-7 text-base"
                        disabled={isLeaving}
                        onClick={() => leave(false)}
                    >
                        Go back without paying
                    </Button>
                </div>
            </div>
        </SitePage>
    );
}
