import { Link } from '@inertiajs/react';
import { ChevronRight } from 'lucide-react';
import { PortalLayout } from '@/layouts/portal-layout';

const groups: { name: string; pages: [href: string, title: string, description: string][] }[] = [
    {
        name: 'Your company',
        pages: [
            ['/settings/company', 'Company details', 'Name, logo, address and how customers reach you'],
            [
                '/settings/terms',
                'Terms and cancellation fees',
                'What customers accept before they book, and the waiver',
            ],
        ],
    },
    {
        name: 'Your booking site',
        pages: [
            ['/settings/site/features', 'What your site offers', 'Booking, reviews, private trips and news'],
            ['/settings/site/look', 'Look', 'The theme and the color'],
            ['/settings/site/first-page', 'First page', 'The large photo and the words on it'],
            ['/settings/site', 'About, impact and questions', 'Who you are, what you do for the places, and answers'],
            [
                '/settings/site/places',
                'Where you run trips',
                'One area, one country or several, and a text for each place',
            ],
            ['/settings/button', 'Booking button', 'For a website that you have already'],
        ],
    },
    {
        name: 'Money and email',
        pages: [
            ['/settings/payments', 'How guests pay', 'GCash, bank or online, and when the rest is due'],
            ['/settings/tax', 'Tax and receipts', 'Your TIN, payment receipts, and which bookings need an invoice'],
            ['/settings/email', 'Your email service', "Send guests' emails from your own address"],
        ],
    },
    {
        name: 'Details and data',
        pages: [
            [
                '/settings/guest-details',
                "Guests' details",
                'How long you keep them, and what you keep about one person',
            ],
            ['/settings/import', 'Bring your data along', 'Packages, departures and bookings from a spreadsheet'],
            ['/settings/export', 'Download your data', 'Everything you have here, in files you can open'],
            ['/settings/support', 'Support access', 'Let Tourkada into your account for 24 hours'],
        ],
    },
];

export default function Index() {
    return (
        <PortalLayout title="Settings">
            {groups.map(({ name, pages }) => (
                <section key={name} aria-label={name} className="grid gap-3 lg:grid-cols-[12rem_1fr]">
                    <h2 className="font-semibold lg:pt-3">{name}</h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {pages.map(([href, title, description]) => (
                            <li key={href}>
                                <Link
                                    href={href}
                                    className="flex min-h-14 items-center gap-4 px-4 py-2.5 outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                >
                                    <span className="grid min-w-0 flex-1">
                                        <span className="font-medium">{title}</span>
                                        <span className="text-sm text-muted-foreground">{description}</span>
                                    </span>
                                    <ChevronRight aria-hidden className="size-4 shrink-0 text-muted-foreground" />
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>
            ))}
        </PortalLayout>
    );
}
