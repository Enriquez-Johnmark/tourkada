import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Brand } from '@/components/brand';
import { Weave } from '@/components/weave';
import { telLink } from '@/lib/format';
import type { SharedProps } from '@/types';

/** The frame of a company's own site. `header` sits on the brand color, under the menu. */
export function SiteLayout({ header, children }: { header?: ReactNode; children: ReactNode }) {
    const { flash } = usePage<SharedProps>();

    return (
        <div className="site flex min-h-svh flex-col">
            <Brand />
            <a
                href="#main"
                className="absolute left-4 top-0 z-20 -translate-y-full rounded-b-md bg-white px-4 py-3 font-medium text-foreground focus:translate-y-0"
            >
                Skip to the page
            </a>
            <Menu />
            <main id="main" className="flex-1">
                <div className="relative isolate overflow-hidden bg-primary text-primary-foreground">{header}</div>
                {typeof flash.toast === 'string' && (
                    <p role="status" className="bg-(--brand-tint) text-lg font-medium">
                        <span className="mx-auto block max-w-6xl px-5 py-4 sm:px-8">{flash.toast}</span>
                    </p>
                )}
                {children}
            </main>
            <Footer />
        </div>
    );
}

export const onBrand =
    'rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-white';

function Menu() {
    const { site } = usePage<SharedProps>().props;

    return (
        <header className="bg-primary text-primary-foreground">
            <div className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-x-8 gap-y-1 px-5 py-4 sm:px-8">
                <Link href="/" className={`${onBrand} flex min-h-11 items-center`}>
                    {site.logo ? (
                        // A logo may have the brand color itself, so it sits on a white label...
                        <img
                            src={`/pictures/${site.logo}`}
                            alt={site.name}
                            className="h-12 w-auto max-w-48 rounded-md bg-white object-contain p-1.5"
                        />
                    ) : (
                        <span className="font-display text-xl font-bold">{site.name}</span>
                    )}
                </Link>
                <nav aria-label="Main" className="flex w-full flex-wrap gap-x-6 text-[0.9375rem] font-medium sm:w-auto">
                    <Link href="/" className={`${onBrand} flex min-h-11 items-center`}>
                        Trips
                    </Link>
                    {site.has_posts && (
                        <Link href="/blog" className={`${onBrand} flex min-h-11 items-center`}>
                            Blog
                        </Link>
                    )}
                    <Link href="/my-booking" className={`${onBrand} flex min-h-11 items-center`}>
                        My booking
                    </Link>
                    <Link href="/contact" className={`${onBrand} flex min-h-11 items-center`}>
                        {site.is_answering ? 'Chat with us' : 'Contact'}
                    </Link>
                </nav>
            </div>
        </header>
    );
}

function Footer() {
    const { site, auth } = usePage<SharedProps>().props;
    const contact = site.contact;

    return (
        <footer id="contact" className="mt-20 bg-(--brand-deep) text-white">
            <Weave seed={site.name} className="h-5" />
            <div className="mx-auto grid max-w-6xl gap-10 px-5 py-12 sm:px-8 md:grid-cols-[2fr_1fr]">
                <div className="grid content-start gap-3">
                    <h2 className="text-2xl font-bold">Talk to {site.name}</h2>
                    <ul className="grid gap-1 text-[0.9375rem]">
                        <li>
                            <Link href="/contact" className={`${onBrand} inline-flex min-h-11 items-center underline`}>
                                Write to us
                            </Link>
                        </li>
                        {contact?.phone && (
                            <li>
                                <a
                                    href={telLink(contact.phone)}
                                    className={`${onBrand} inline-flex min-h-11 items-center underline`}
                                >
                                    {contact.phone}
                                </a>
                            </li>
                        )}
                        {contact?.email && (
                            <li>
                                <a
                                    href={`mailto:${contact.email}`}
                                    className={`${onBrand} inline-flex min-h-11 items-center break-all underline`}
                                >
                                    {contact.email}
                                </a>
                            </li>
                        )}
                        {contact?.address && <li className="max-w-sm whitespace-pre-line py-2">{contact.address}</li>}
                    </ul>
                </div>
                <div className="grid content-start gap-3 text-sm md:justify-items-end md:text-right">
                    {contact?.dot_accreditation && <p>DOT accreditation {contact.dot_accreditation}</p>}
                    <p>All times are Philippine time.</p>
                    <Link
                        href={auth ? '/portal' : '/login'}
                        className={`${onBrand} inline-flex min-h-11 items-center underline`}
                    >
                        {auth ? 'Go to your work pages' : 'Staff and agent sign-in'}
                    </Link>
                </div>
            </div>
        </footer>
    );
}
