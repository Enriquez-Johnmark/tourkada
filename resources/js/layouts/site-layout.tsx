import { Link, usePage } from '@inertiajs/react';
import { ArrowUpRight, Menu as MenuIcon, X } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { Brand } from '@/components/brand';
import { CurrencyChoice } from '@/components/guide-price';
import { IslandChart } from '@/components/island-chart';
import { Button } from '@/components/ui/button';
import { telLink } from '@/lib/format';
import type { SharedProps } from '@/types';

const focus = 'outline-none focus-visible:ring-[3px] focus-visible:ring-ring';
const focusOnBrand = 'rounded-sm outline-none focus-visible:ring-[3px] focus-visible:ring-white';

/** The frame of a company's own site. */
export function SiteLayout({ children }: { children: ReactNode }) {
    const { flash, props } = usePage<SharedProps>();

    return (
        <div data-theme={props.site.theme} className="site flex min-h-svh flex-col">
            <Brand />
            <a
                href="#main"
                className="absolute left-4 top-0 z-50 -translate-y-full print:hidden rounded-b-xl bg-foreground px-4 py-3 font-medium text-white focus:translate-y-0"
            >
                Skip to the page
            </a>
            <Header />
            <main id="main" className="flex-1">
                {typeof flash.toast === 'string' && (
                    <div className="mx-auto max-w-7xl px-5 pt-4 sm:px-8">
                        <p role="status" className="rounded-2xl bg-(--brand-tint) px-5 py-4 text-lg font-medium">
                            {flash.toast}
                        </p>
                    </div>
                )}
                {children}
            </main>
            <Footer />
        </div>
    );
}

function Header() {
    const { site } = usePage<SharedProps>().props;
    const [isOpen, setIsOpen] = useState(false);
    const hasBoth = site.has.boats && site.has.rides;
    const links: { href: string; label: string; short?: string }[] = [
        { href: '/', label: 'Trips' },
        ...(site.has.destinations ? [{ href: '/destinations', label: 'Destinations' }] : []),
        ...(site.has.boats ? [{ href: '/boats', label: 'Private boats', short: hasBoth ? 'Boats' : undefined }] : []),
        ...(site.has.rides ? [{ href: '/vans', label: 'Private vans', short: hasBoth ? 'Vans' : undefined }] : []),
        ...(site.has.reviews ? [{ href: '/reviews', label: 'Reviews' }] : []),
        ...(site.has.about ? [{ href: '/about', label: 'About us' }] : []),
        ...(site.has.impact ? [{ href: '/our-impact', label: 'Our impact' }] : []),
        ...(site.has.posts ? [{ href: '/blog', label: 'Blog' }] : []),
        { href: '/contact', label: site.is_answering ? 'Chat with us' : 'Contact' },
    ];
    // On a tablet, a long menu would leave no room for the company's name...
    const isLong = links.length > 5;

    return (
        <header
            className="sticky top-0 z-40 bg-white print:static"
            onKeyDown={(event) => event.key === 'Escape' && setIsOpen(false)}
        >
            <div className="mx-auto flex h-18 max-w-7xl items-center justify-between gap-4 px-5 sm:px-8">
                <Link href="/" className={`${focus} flex min-h-11 min-w-0 items-center rounded-lg`}>
                    {site.logo ? (
                        <img
                            src={`/pictures/${site.logo}`}
                            alt={site.name}
                            className="h-11 w-auto max-w-44 object-contain object-left"
                        />
                    ) : (
                        <span className="truncate font-display text-xl font-bold tracking-tight">{site.name}</span>
                    )}
                </Link>
                <nav aria-label="Main" className="flex print:hidden shrink-0 items-center gap-1">
                    {links.map(({ href, label, short }) => (
                        <Link
                            key={href}
                            href={href}
                            className={`${focus} hidden min-h-11 items-center rounded-pill font-medium transition-colors hover:bg-(--brand-tint) ${isLong ? 'px-3 xl:flex' : 'px-4 lg:flex'}`}
                        >
                            {short ?? label}
                        </Link>
                    ))}
                    <Link
                        href="/my-booking"
                        className={`${focus} flex min-h-11 items-center rounded-pill border border-foreground/20 px-4 font-medium transition-colors hover:border-foreground lg:ml-3 lg:px-5`}
                    >
                        My booking
                    </Link>
                    <button
                        type="button"
                        aria-expanded={isOpen}
                        aria-controls="menu"
                        aria-label="Menu"
                        className={`${focus} -mr-2 grid size-11 place-items-center rounded-pill ${isLong ? 'xl:hidden' : 'lg:hidden'}`}
                        onClick={() => setIsOpen(!isOpen)}
                    >
                        {isOpen ? <X aria-hidden="true" /> : <MenuIcon aria-hidden="true" />}
                    </button>
                </nav>
            </div>
            <nav
                id="menu"
                aria-label="Menu"
                hidden={!isOpen}
                className={`absolute inset-x-3 top-full rounded-3xl bg-white p-3 shadow-float ${isLong ? 'xl:hidden' : 'lg:hidden'}`}
            >
                {links.map(({ href, label }) => (
                    <Link
                        key={href}
                        href={href}
                        className={`${focus} flex min-h-14 items-center rounded-2xl px-4 text-2xl font-semibold tracking-tight`}
                    >
                        {label}
                    </Link>
                ))}
            </nav>
        </header>
    );
}

function Footer() {
    const { site, auth } = usePage<SharedProps>().props;
    const contact = site.contact;

    return (
        <footer id="contact" className="mt-24 grid gap-2 px-3 pb-3 print:hidden sm:px-4 sm:pb-4 lg:mt-32">
            <div className="relative isolate overflow-hidden rounded-4xl bg-primary text-primary-foreground">
                <IslandChart
                    seed={site.name}
                    isOutline
                    className="absolute inset-y-0 right-0 -z-10 hidden w-3/5 md:block"
                />
                <div className="mx-auto grid max-w-7xl gap-10 px-6 py-14 sm:px-8 sm:py-20 lg:py-24">
                    <h2 className="max-w-[14ch] text-[clamp(2.5rem,6.5vw,5rem)] font-bold leading-[0.98] tracking-[-0.04em]">
                        Talk to {site.name}
                    </h2>
                    <div className="flex flex-wrap items-center gap-x-8 gap-y-4 text-lg font-medium">
                        <Button
                            asChild
                            data-bright
                            className="h-13 bg-white px-7 has-[>svg]:px-7 text-base text-foreground hover:bg-white/90 focus-visible:ring-white/60"
                        >
                            <Link href="/contact">
                                {site.is_answering ? 'Chat with us' : 'Write to us'}
                                <ArrowUpRight aria-hidden="true" className="size-5" />
                            </Link>
                        </Button>
                        {contact?.phone && (
                            <a
                                href={telLink(contact.phone)}
                                className={`${focusOnBrand} inline-flex min-h-11 items-center underline-offset-4 hover:underline`}
                            >
                                {contact.phone}
                            </a>
                        )}
                        {contact?.email && (
                            <a
                                href={`mailto:${contact.email}`}
                                className={`${focusOnBrand} inline-flex min-h-11 items-center break-all underline-offset-4 hover:underline`}
                            >
                                {contact.email}
                            </a>
                        )}
                    </div>
                </div>
            </div>
            <div className="mx-auto flex w-full max-w-7xl flex-wrap items-center gap-x-8 gap-y-1 px-2 py-4 text-sm sm:px-8">
                {contact?.address && <p className="py-2 whitespace-pre-line md:mr-auto">{contact.address}</p>}
                {contact?.dot_accreditation && <p>DOT accreditation {contact.dot_accreditation}</p>}
                <p>
                    {site.has.trips_abroad
                        ? 'Times are Philippine time, unless they say otherwise.'
                        : 'All times are Philippine time.'}
                </p>
                <CurrencyChoice />
                {site.has.news && (
                    <Link
                        href="/news"
                        className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                    >
                        News by email
                    </Link>
                )}
                {site.has.gift_vouchers && (
                    <Link
                        href="/gift-vouchers"
                        className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                    >
                        Gift vouchers
                    </Link>
                )}
                {site.has.private_trips && (
                    <Link
                        href="/private-trips"
                        className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                    >
                        Private trips
                    </Link>
                )}
                {site.has.questions && (
                    <Link
                        href="/questions"
                        className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                    >
                        Common questions
                    </Link>
                )}
                {site.has.registration && (
                    <Link
                        href="/registration"
                        className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                    >
                        Our registration
                    </Link>
                )}
                <Link
                    href={auth ? '/portal' : '/login'}
                    className={`${focus} inline-flex min-h-11 items-center rounded-sm underline underline-offset-4`}
                >
                    {auth ? 'Go to your work pages' : 'Staff and agent sign-in'}
                </Link>
            </div>
        </footer>
    );
}
