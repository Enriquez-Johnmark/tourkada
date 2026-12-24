import { Link, useForm } from '@inertiajs/react';
import { CheckChoice } from '@/components/choice';
import { FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';

interface Features {
    takes_online_bookings: boolean;
    asks_for_reviews: boolean;
    takes_private_trips: boolean;
    rents_boats: boolean;
    rents_vans: boolean;
    sells_gift_vouchers: boolean;
    sends_news: boolean;
}

interface Props {
    url: string;
    /** What the company still has to fill in before customers can book. */
    missing: string[];
    /** Whether guests can see how to pay. */
    takes_payments: boolean;
    features: Features;
}

const choices: { id: keyof Features; title: string; description: string }[] = [
    {
        id: 'takes_online_bookings',
        title: 'Let customers book on the site',
        description:
            'A booking holds its seats for 24 hours, until you accept the payment or confirm it yourself. While this is off, your site only shows your trips.',
    },
    {
        id: 'asks_for_reviews',
        title: 'Ask guests for a review after their trip',
        description:
            'One email per booking, the day after the trip. Reviews appear on your site at once, good or bad, and you can reply to them.',
    },
    {
        id: 'takes_private_trips',
        title: 'Let groups ask for a private trip',
        description:
            'Adds a page with a form to your site. Requests arrive in Messages, and you decide about each one.',
    },
    {
        id: 'rents_boats',
        title: 'Rent out whole boats',
        description:
            'One group books a boat for only themselves, on a free day they choose. After you save, choose Whole boat next to a boat under Vans and boats to add its trips and prices.',
    },
    {
        id: 'rents_vans',
        title: 'Rent out vans with a driver',
        description:
            'Guests book a whole van for a ride, such as from the airport to their hotel. After you save, choose Private vans in the menu to add your rides and prices.',
    },
    {
        id: 'sells_gift_vouchers',
        title: 'Sell gift vouchers',
        description:
            'Someone pays now, and a friend or relative books with a code later. A voucher never expires, because the law in the Philippines says so. You find them in the menu under Gift vouchers.',
    },
    {
        id: 'sends_news',
        title: 'Send news by email',
        description:
            'People can ask for it on your site and when they book. Only those who say yes from their own inbox get it, and each email has a link that stops it.',
    },
];

export default function SiteFeatures({ url, missing, takes_payments, features }: Props) {
    const { data, setData, put, processing, errors, isDirty } = useForm({ ...features });

    return (
        <PortalLayout isForm title="What your site offers" back={{ href: '/settings', label: 'settings' }}>
            <p className="max-w-prose">
                Your published packages and their dates are on{' '}
                <a href={url} className="wrap-break-word underline underline-offset-4">
                    {url}
                </a>
                .
            </p>
            {missing.length > 0 && !features.takes_online_bookings && (
                <p className="max-w-prose rounded-md border bg-card px-3 py-2 text-sm">
                    Before customers can book, add {missing.join(', ')}. You find them under{' '}
                    <Link href="/settings/company" className="underline underline-offset-4">
                        Company details
                    </Link>{' '}
                    and{' '}
                    <Link href="/settings/terms" className="underline underline-offset-4">
                        Terms and cancellation fees
                    </Link>
                    .
                </p>
            )}
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    put('/settings/site/features', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Turn on what you offer" hint="Your site and your menu show only what is on.">
                    <div className="grid gap-2">
                        {choices.map(({ id, title, description }) => (
                            <div key={id} className="grid gap-1">
                                <CheckChoice
                                    title={title}
                                    checked={data[id]}
                                    onChange={(checked) => setData(id, checked)}
                                >
                                    {description}
                                </CheckChoice>
                                {id === 'sells_gift_vouchers' && data[id] && !takes_payments && (
                                    <p className="px-3 text-sm">
                                        Nobody can buy one yet. First say{' '}
                                        <Link href="/settings/payments" className="underline underline-offset-4">
                                            how guests pay
                                        </Link>
                                        .
                                    </p>
                                )}
                                <FieldError message={errors[id]} />
                            </div>
                        ))}
                    </div>
                </Section>
                <SaveBar label="Save" processing={processing} isDirty={isDirty} />
            </form>
        </PortalLayout>
    );
}
