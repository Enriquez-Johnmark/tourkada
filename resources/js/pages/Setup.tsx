import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import { ChevronRight, Circle, CircleCheck } from 'lucide-react';
import { PortalLayout } from '@/layouts/portal-layout';

type Step = 'trip_reach' | 'contact_details' | 'brand_color' | 'policies' | 'published_package' | 'ways_to_pay';

const steps: { id: Step; title: string; description: string; href: string }[] = [
    {
        id: 'trip_reach',
        title: 'Say where you run trips',
        description: 'One area, one country or several countries. Your site gets the menu that fits.',
        href: '/settings/site/places',
    },
    {
        id: 'published_package',
        title: 'Publish your first tour package',
        description: 'Add the itinerary, price and guest limits, then publish it.',
        href: '/packages',
    },
    {
        id: 'contact_details',
        title: 'Add your contact details',
        description: 'The email and phone number customers can reach you on.',
        href: '/settings/company#contact_email',
    },
    {
        id: 'ways_to_pay',
        title: 'Say how guests pay you',
        description: 'Add your GCash number or bank account. Guests send money straight to you.',
        href: '/settings/payments',
    },
    {
        id: 'policies',
        title: 'Write your booking terms and cancellation policy',
        description: 'Customers will accept these before they book.',
        href: '/settings/terms',
    },
    {
        id: 'brand_color',
        title: 'Choose how your site looks',
        description: 'Pick a theme and your color, and see your own site in it.',
        href: '/settings/site/look',
    },
];

export default function Setup({ missing }: { missing: Step[] }) {
    return (
        <PortalLayout title="Set up your company">
            <p className="text-muted-foreground">
                {missing.length === 0
                    ? "You're all set. You can change any of these later."
                    : `${steps.length - missing.length} of ${steps.length} done. Do these in any order.`}
            </p>
            <ul className="divide-y rounded-lg border bg-card">
                {steps.map((step) => {
                    const done = !missing.includes(step.id);
                    const Icon = done ? CircleCheck : Circle;

                    return (
                        <li key={step.id}>
                            <Link
                                href={step.href}
                                className="flex items-center gap-4 px-4 py-4 outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50"
                            >
                                <Icon
                                    aria-hidden
                                    className={cn('size-5 shrink-0', done ? 'text-primary' : 'text-muted-foreground')}
                                />
                                <span className="grid min-w-0 flex-1 gap-0.5">
                                    <span className="font-medium">
                                        {step.title}
                                        {done && <span className="sr-only"> (done)</span>}
                                    </span>
                                    <span className="text-sm text-muted-foreground">{step.description}</span>
                                </span>
                                <ChevronRight aria-hidden className="size-4 shrink-0 text-muted-foreground" />
                            </Link>
                        </li>
                    );
                })}
            </ul>
            <p>
                Do you have your packages and bookings in a spreadsheet?{' '}
                <Link href="/settings/import" className="underline underline-offset-4">
                    Bring them along
                </Link>
            </p>
        </PortalLayout>
    );
}
