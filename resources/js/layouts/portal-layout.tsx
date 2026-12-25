import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import {
    ArrowLeft,
    Building2,
    BusFront,
    CalendarDays,
    ChartNoAxesColumn,
    CircleCheck,
    CircleQuestionMark,
    CircleUser,
    ContactRound,
    Gift,
    History,
    ListChecks,
    Mail,
    Megaphone,
    MessagesSquare,
    LogOut,
    Map,
    Menu as MenuIcon,
    Newspaper,
    Presentation,
    ReceiptText,
    Settings,
    Star,
    Sun,
    Tag,
    Ticket,
    Users,
    Wallet,
    X,
} from 'lucide-react';
import { type ReactNode, useEffect, useState } from 'react';
import { BackTo } from '@/components/form-section';
import { Brand, SiteName } from '@/components/brand';
import { Button } from '@/components/ui/button';
import { forgetKeptPages, refreshKeptPages } from '@/lib/kept-pages';
import { formatDateTime, roleNames } from '@/lib/format';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    /** The page above this one. A form's "Cancel" goes there too. */
    back?: { href: string; label: string };
    /** Words about the state, beside the title. */
    badges?: ReactNode;
    actions?: ReactNode;
    /** A page with one form, which reads best in a narrow column. */
    isForm?: boolean;
    children: ReactNode;
}

/** Pages whose address doesn't start with the menu link they belong to. */
const sections: [RegExp, string][] = [
    [/^\/(schedules|blackout-dates|vehicles)/, '/departures'],
    [/^\/departures\/\d+\/bookings/, '/bookings'],
    [/^\/agent\/departures/, '/agent/bookings'],
    [/^\/ticket-checks/, '/departures'],
    [/^\/ride-bookings/, '/rides'],
];

/** Every page of the portal, in the groups that the menu shows. The first group is for the start of the day. */
const menu = ({ auth, site }: SharedProps) => {
    const { can } = auth ?? {};
    const count = (label: string, number = 0) => (number > 0 ? `${label} (${number})` : label);

    return [
        {
            name: null,
            links: [
                { href: '/portal', label: 'Today', icon: Sun, visible: can?.manage_packages },
                { href: '/setup', label: 'Setup', icon: ListChecks, visible: auth?.needs_setup },
                {
                    href: '/messages',
                    label: count('Messages', auth?.messages_waiting),
                    icon: MessagesSquare,
                    visible: can?.manage_packages,
                },
                { href: '/companies', label: 'Companies', icon: Building2, visible: can?.manage_companies },
                {
                    href: '/demonstrations',
                    label: 'Demonstrations',
                    icon: Presentation,
                    visible: can?.manage_companies,
                },
                { href: '/notices', label: 'Notices', icon: Megaphone, visible: can?.manage_companies },
                { href: '/agent/bookings', label: 'Bookings', icon: Ticket, visible: can?.book_as_agent },
                { href: '/agent/referrals', label: 'Referrals', icon: Tag, visible: can?.book_as_agent },
            ],
        },
        {
            name: 'Guests',
            links: [
                { href: '/bookings', label: 'Bookings', icon: Ticket, visible: can?.manage_packages },
                {
                    href: '/payments',
                    label: count('Payments', auth?.payments_waiting),
                    icon: Wallet,
                    visible: can?.manage_packages,
                },
                {
                    href: '/invoices',
                    label: count('Invoices', auth?.invoices_waiting ?? 0),
                    icon: ReceiptText,
                    visible: auth !== null && auth.invoices_waiting !== null,
                },
                { href: '/vouchers', label: 'Gift vouchers', icon: Gift, visible: auth?.has_vouchers },
                { href: '/customers', label: 'Customers', icon: ContactRound, visible: can?.manage_packages },
            ],
        },
        {
            name: 'Trips',
            links: [
                { href: '/departures', label: 'Departures', icon: CalendarDays, visible: can?.manage_packages },
                { href: '/packages', label: 'Packages', icon: Map, visible: can?.manage_packages },
                { href: '/rides', label: 'Private vans', icon: BusFront, visible: auth?.rents_vans },
            ],
        },
        {
            name: 'Getting known',
            links: [
                { href: '/affiliate-codes', label: 'Codes', icon: Tag, visible: can?.manage_packages },
                { href: '/guest-reviews', label: 'Reviews', icon: Star, visible: can?.manage_packages },
                { href: '/posts', label: 'Blog', icon: Newspaper, visible: can?.manage_packages },
                { href: '/newsletters', label: 'News', icon: Mail, visible: can?.manage_packages && site.has.news },
            ],
        },
        {
            name: 'Company',
            links: [
                { href: '/reports', label: 'Reports', icon: ChartNoAxesColumn, visible: can?.manage_packages },
                { href: '/staff', label: 'Staff', icon: Users, visible: can?.manage_staff },
                { href: '/audit-log', label: 'Audit log', icon: History, visible: can?.view_audit_log },
                { href: '/settings', label: 'Settings', icon: Settings, visible: can?.manage_company },
            ],
        },
    ];
};

export function PortalLayout({ title, back, badges, actions, isForm = false, children }: Props) {
    const { props, url, flash } = usePage<SharedProps>();
    const { auth, site, support, help, notices } = props;

    useEffect(() => void refreshKeptPages(), []);

    const waiting = (auth?.messages_waiting ?? 0) + (auth?.payments_waiting ?? 0);
    const groups = menu(props)
        .map(({ name, links }) => ({ name, links: links.filter(({ visible }) => visible) }))
        .filter(({ links }) => links.length > 0);
    // A few links fit under the name of the company, also on a phone...
    const isShort = groups.reduce((count, { links }) => count + links.length, 0) <= 4;
    const [isOpen, setIsOpen] = useState(false);
    const section = sections.find(([address]) => address.test(url))?.[1] ?? url;

    return (
        <div className="min-h-svh md:grid print:block md:grid-cols-[14rem_minmax(0,1fr)]">
            <Brand />
            <aside
                onKeyDown={(event) => event.key === 'Escape' && setIsOpen(false)}
                className="flex min-w-0 print:hidden flex-wrap items-center gap-x-4 gap-y-2 border-b bg-card px-4 py-3 md:sticky md:top-0 md:h-svh md:flex-col md:items-stretch md:gap-6 md:border-r md:border-b-0 md:p-4"
            >
                <Link href="/portal" className="min-w-0 font-semibold text-primary md:px-2">
                    <SiteName />
                </Link>
                {groups.length > 0 && (
                    <nav
                        id="menu"
                        aria-label="Main"
                        className={cn(
                            'order-last w-full gap-x-4 gap-y-5 md:order-none md:-mx-2 md:flex md:w-auto md:flex-1 md:flex-col md:gap-4 md:overflow-y-auto md:px-2',
                            isShort ? 'flex flex-wrap' : 'grid-cols-2 pt-3 pb-1',
                            !isShort && (isOpen ? 'grid' : 'hidden'),
                        )}
                    >
                        {groups.map(({ name, links }) => (
                            <div key={name ?? ''} className={cn(!name && !isShort && 'col-span-2')}>
                                {name && (
                                    <p id={`menu-${name}`} className="px-2 pb-1 text-xs text-muted-foreground">
                                        {name}
                                    </p>
                                )}
                                <ul
                                    aria-labelledby={name ? `menu-${name}` : undefined}
                                    className={cn('md:grid', name ? 'grid' : 'flex flex-wrap gap-x-1')}
                                >
                                    {links.map(({ href, label, icon: Icon }) => (
                                        <li key={href}>
                                            <Link
                                                href={href}
                                                aria-current={section.startsWith(href) ? 'page' : undefined}
                                                onClick={() => setIsOpen(false)}
                                                className={cn(
                                                    'flex min-h-11 items-center gap-2 rounded-md px-2 text-sm text-muted-foreground hover:bg-accent hover:text-foreground md:min-h-9',
                                                    section.startsWith(href) &&
                                                        'bg-secondary font-medium text-foreground',
                                                )}
                                            >
                                                <Icon aria-hidden className="size-4 shrink-0" />
                                                {label}
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        ))}
                    </nav>
                )}
                {auth && (
                    <div className="ml-auto flex items-center gap-1 md:mt-auto md:ml-0 md:gap-2">
                        {groups.length > 0 && !isShort && (
                            <Button
                                variant="outline"
                                aria-expanded={isOpen}
                                aria-controls="menu"
                                className="h-11 md:hidden"
                                onClick={() => setIsOpen(!isOpen)}
                            >
                                {isOpen ? <X aria-hidden /> : <MenuIcon aria-hidden />}
                                {waiting > 0 && !isOpen ? `Menu (${waiting})` : 'Menu'}
                            </Button>
                        )}
                        <Link
                            // A visiting team member has no account to edit here...
                            href={auth.user.role === 'support' ? '/portal' : '/account'}
                            aria-current={url.startsWith('/account') ? 'page' : undefined}
                            className="flex size-11 min-w-0 items-center justify-center rounded-md hover:bg-accent aria-[current]:bg-secondary md:block md:size-auto md:flex-1 md:px-2 md:py-1.5"
                        >
                            <CircleUser aria-hidden className="size-5 md:hidden" />
                            <span className="sr-only md:not-sr-only md:block md:truncate md:text-sm md:font-medium">
                                {auth.user.name}
                            </span>
                            <span className="hidden text-xs text-muted-foreground md:block">
                                {roleNames[auth.user.role]}
                            </span>
                        </Link>
                        <Button asChild variant="ghost" size="icon">
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                aria-label="Sign out"
                                title="Sign out"
                                onBefore={() => void forgetKeptPages()}
                            >
                                <LogOut />
                            </Link>
                        </Button>
                    </div>
                )}
            </aside>
            <main className="min-w-0 px-4 py-6 md:px-8 md:py-8">
                <div
                    className={cn(
                        'mx-auto grid max-w-5xl grid-cols-[minmax(0,1fr)] gap-6',
                        isForm && 'lg:grid-cols-[minmax(0,48rem)]',
                    )}
                >
                    <header className="grid gap-1">
                        {back && (
                            <Link
                                href={back.href}
                                className="-ml-1 flex min-h-11 w-fit items-center gap-1.5 rounded-md px-1 text-sm text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 md:min-h-8 print:hidden"
                            >
                                <ArrowLeft aria-hidden className="size-4" />
                                Back to {back.label}
                            </Link>
                        )}
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <div className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
                                <h1 className="min-w-0 text-2xl font-semibold tracking-tight break-words">{title}</h1>
                                {badges}
                            </div>
                            {(actions || auth) && (
                                <div className="flex flex-wrap items-center gap-2 print:hidden">
                                    {actions}
                                    {auth && !url.startsWith('/help') && (
                                        <Button variant="ghost" asChild>
                                            <Link href={help ? `/help/${help}` : '/help'}>
                                                <CircleQuestionMark aria-hidden />
                                                Help
                                            </Link>
                                        </Button>
                                    )}
                                </div>
                            )}
                        </div>
                    </header>
                    {!site.is_platform &&
                        notices.map(({ id, body }) => (
                            <section
                                key={id}
                                aria-label="Notice from Tourkada"
                                className="flex gap-3 rounded-md border border-primary/40 bg-card px-3 py-2 print:hidden"
                            >
                                <Megaphone aria-hidden className="mt-1 size-4 shrink-0 text-primary" />
                                <p className="max-w-prose whitespace-pre-line break-words">{body}</p>
                            </section>
                        ))}
                    {support && <SupportNotice {...support} />}
                    {typeof flash.toast === 'string' && <Toast key={flash.toast}>{flash.toast}</Toast>}
                    <BackTo value={back?.href ?? null}>{children}</BackTo>
                </div>
            </main>
        </div>
    );
}

/** What just happened. It stays in view, because the form may be far down the page. */
function Toast({ children }: { children: string }) {
    const [isOpen, setIsOpen] = useState(true);

    return (
        <div className={cn('sticky top-3 z-20', !isOpen && 'hidden')}>
            <div className="flex items-start gap-2 rounded-md border border-primary/40 bg-card py-1 pr-1 pl-3 text-sm shadow-sm">
                <CircleCheck aria-hidden className="mt-2.5 size-4 shrink-0 text-primary" />
                <p role="status" className="min-w-0 flex-1 py-2 font-medium">
                    {children}
                </p>
                <Button variant="ghost" size="icon-sm" aria-label="Close this message" onClick={() => setIsOpen(false)}>
                    <X />
                </Button>
            </div>
        </div>
    );
}

function SupportNotice({ until, visitors }: NonNullable<SharedProps['support']>) {
    const { auth } = usePage<SharedProps>().props;
    const end = formatDateTime(until);

    return (
        <p className="rounded-md border border-primary/40 bg-card px-3 py-2 text-sm print:hidden">
            {auth?.user.role === 'support'
                ? `You're visiting until ${end}. The company sees everything you change.`
                : visitors.length > 0
                  ? `${visitors.join(' and ')} can see and change your bookings until ${end}.`
                  : `Tourkada support can open your account until ${end}.`}{' '}
            {auth?.can.manage_company && (
                <Link href="/settings/support" className="underline underline-offset-4">
                    Support access
                </Link>
            )}
        </p>
    );
}
