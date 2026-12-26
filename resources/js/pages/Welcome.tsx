import { useForm } from '@inertiajs/react';
import { cn } from 'cn';
import { type CSSProperties, type ReactNode, useState } from 'react';
import { Field } from '@/components/field';
import { IslandChart } from '@/components/island-chart';
import { SeatDemo } from '@/components/seat-demo';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { focusFirstError } from '@/lib/forms';

const focus = 'outline-none focus-visible:ring-[3px] focus-visible:ring-ring';

/** What a company does with a trip, in the order that it happens. */
const story = [
    {
        when: 'When you plan',
        what: 'Put a trip on one date, or on every Friday for a year.',
        more: 'Give it a van and a boat, and we warn you when they are too small or needed twice. Set the fewest guests it needs, and hear in time when there are too few.',
    },
    {
        when: 'When guests book',
        what: 'They book on your site, without an account.',
        more: 'They see your trips, your prices and the seats that are left. Agents book for their own customers, and your office adds whoever calls or walks in.',
    },
    {
        when: 'Before the trip',
        what: 'Everyone knows where to be, and when.',
        more: 'Guests get a reminder by email, and hear when something changes. You see who gets on where, who shares a room, and who still has to sign the waiver.',
    },
    {
        when: 'On the day',
        what: 'Your guide checks guests in on a phone.',
        more: 'Scan a ticket or press a name. It also works on an island without a signal, and sends who came when the signal is back.',
    },
    {
        when: 'After the trip',
        what: 'You see what the trip brought in, and what it cost.',
        more: 'Guests are asked for a review, and agents get their points.',
    },
];

const facts = [
    {
        title: 'Money goes straight to you.',
        text: 'Guests pay by card or e-wallet through your own PayMongo, Maya or Xendit account, or send it to your GCash or bank. Tourkada never holds it, and compares its records with your provider for you.',
    },
    {
        title: 'Your guests stay yours.',
        text: 'No other company can see them. We can’t either, unless you let us in for a day to help you.',
    },
    {
        title: 'You can always leave.',
        text: 'Download all your data whenever you like, in files that open in Excel.',
    },
    {
        title: 'You can rent out a whole boat.',
        text: 'A group picks a trip and a free day on your site. That boat is then closed to everyone else until it is back.',
    },
    {
        title: 'You can rent out a van with a driver.',
        text: 'A guest picks a ride, a day and a time, and pays one price for the whole van. We only offer times at which a van is free.',
    },
    {
        title: 'You can sell gift vouchers.',
        text: 'Someone pays now, and a friend books a trip with the code later. What the trip doesn’t use stays on the voucher.',
    },
    {
        title: 'No invoice is forgotten.',
        text: 'You write your invoices as you do now. Tourkada shows which bookings still need one, keeps the numbers, and gives guests a payment receipt.',
    },
    {
        title: 'You can start with what you have.',
        text: 'Bring your trips, dates and bookings along from a spreadsheet.',
    },
    {
        title: 'It speaks English.',
        text: 'Prices are in Philippine pesos, and times are Philippine time. A trip abroad follows the clock there.',
    },
    { title: 'We haven’t set our prices yet.', text: 'Ask us, and we tell you where we are.' },
];

/** Tourkada's own website, for tour companies. It says only what is true today. */
export default function Welcome() {
    return (
        <div className="site flex min-h-svh flex-col">
            <a
                href="#main"
                className="absolute left-4 top-0 z-50 -translate-y-full rounded-b-xl bg-foreground px-4 py-3 font-medium text-white focus:translate-y-0"
            >
                Skip to the page
            </a>
            <header className="sticky top-0 z-40 bg-white">
                <div className="mx-auto flex h-18 max-w-7xl items-center justify-between gap-3 px-5 sm:px-8">
                    <a
                        href="/"
                        className={cn(
                            focus,
                            'flex min-h-11 items-center rounded-lg text-2xl font-extrabold tracking-[-0.04em] text-primary',
                        )}
                    >
                        Tourkada
                    </a>
                    <nav aria-label="Main" className="flex items-center gap-1">
                        <a
                            href="/sign-in"
                            className={cn(
                                focus,
                                'flex min-h-11 items-center rounded-full px-4 font-medium transition-colors hover:bg-(--brand-tint)',
                            )}
                        >
                            Sign in
                        </a>
                        <Button asChild className="hidden h-11 px-5 text-base sm:inline-flex">
                            <a href="#demonstration">Ask for a demonstration</a>
                        </Button>
                    </nav>
                </div>
            </header>

            <main id="main" className="grid flex-1 grid-cols-[minmax(0,1fr)] gap-24 lg:gap-36">
                <div className="px-3 sm:px-4">
                    <div className="relative isolate overflow-hidden rounded-[2rem] bg-primary text-primary-foreground">
                        <IslandChart
                            seed="Tourkada"
                            isOutline
                            className="absolute inset-0 -z-10 opacity-70 max-lg:hidden"
                        />
                        <div className="mx-auto grid max-w-7xl items-center gap-12 px-5 py-12 sm:px-8 sm:py-16 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)] lg:gap-16 lg:py-24">
                            <div className="grid gap-6">
                                <h1 className="text-[clamp(2.75rem,7vw,5.25rem)] font-bold leading-[0.96] tracking-[-0.04em]">
                                    Sell every seat once.
                                </h1>
                                <p className="max-w-[38ch] text-lg leading-relaxed sm:text-xl">
                                    Tourkada is booking software for tour operators in the Philippines. Your website,
                                    your agents and your office all sell from the same boat.
                                </p>
                                <Button
                                    asChild
                                    className="h-13 w-fit bg-white px-7 text-base text-foreground hover:bg-white/90 focus-visible:ring-white/60"
                                >
                                    <a href="#demonstration">Ask for a demonstration</a>
                                </Button>
                            </div>
                            <SeatDemo />
                        </div>
                    </div>
                </div>

                <Wide>
                    <h2 className="max-w-[16ch] text-[clamp(2.25rem,5.5vw,4rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                        From the plan to the last guest home
                    </h2>
                    <ol className="mt-10 border-t sm:mt-14">
                        {story.map(({ when, what, more }) => (
                            <li
                                key={when}
                                className="grid gap-x-12 gap-y-3 border-b py-8 lg:grid-cols-[14rem_minmax(0,1fr)_minmax(0,1fr)] lg:py-10"
                            >
                                <p className="text-lg text-muted-foreground">{when}</p>
                                <h3 className="text-2xl font-semibold leading-tight tracking-[-0.02em] sm:text-[1.75rem]">
                                    {what}
                                </h3>
                                <p className="max-w-[60ch] text-lg leading-relaxed text-muted-foreground">{more}</p>
                            </li>
                        ))}
                    </ol>
                </Wide>

                <YourSite />

                <Wide>
                    <h2 className="max-w-[18ch] text-[clamp(2.25rem,5.5vw,4rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                        Good to know before you ask
                    </h2>
                    <dl className="mt-10 grid gap-x-12 gap-y-9 sm:mt-14 sm:grid-cols-2 lg:gap-y-12">
                        {facts.map(({ title, text }) => (
                            <div key={title} className="grid content-start gap-2">
                                <dt className="text-xl font-semibold tracking-[-0.015em]">{title}</dt>
                                <dd className="max-w-[48ch] text-lg leading-relaxed text-muted-foreground">{text}</dd>
                            </div>
                        ))}
                    </dl>
                </Wide>

                <Demonstration />
            </main>

            <footer className="mx-auto flex w-full max-w-7xl flex-wrap items-center gap-x-8 gap-y-1 px-5 py-6 text-sm sm:px-8">
                <p className="mr-auto">Tourkada, booking software for tour operators in the Philippines.</p>
                <a
                    href="/sign-in"
                    className={cn(focus, 'inline-flex min-h-11 items-center rounded-sm underline underline-offset-4')}
                >
                    Staff and agent sign-in
                </a>
            </footer>
        </div>
    );
}

function Wide({ children }: { children: ReactNode }) {
    return <section className="mx-auto w-full max-w-7xl px-5 sm:px-8">{children}</section>;
}

/** Colors that white text is easy to read on, as the settings ask for. */
const colors = [
    { name: 'Teal', value: '#0f5c63' },
    { name: 'Brick', value: '#9b2c1f' },
    { name: 'Blue', value: '#1d3fa8' },
    { name: 'Pink', value: '#b0185a' },
    { name: 'Olive', value: '#5c6410' },
] as const;

/** A piece of a booking site that takes the color someone picks. */
function YourSite() {
    const [color, setColor] = useState<string>(colors[1].value);

    return (
        <Wide>
            <div className="grid items-center gap-10 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)] lg:gap-16">
                <div className="grid gap-6">
                    <h2 className="max-w-[12ch] text-[clamp(2.25rem,5.5vw,4rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                        Your name on it, not ours
                    </h2>
                    <p className="max-w-[46ch] text-lg leading-relaxed text-muted-foreground">
                        Each company gets a booking site with its own address, logo, theme, color and photos. You have a
                        website already? Put a button on it that opens your trips.
                    </p>
                    <fieldset>
                        <legend className="mb-3 font-medium">Try a color</legend>
                        <div className="flex flex-wrap gap-2">
                            {colors.map(({ name, value }) => (
                                <label
                                    key={value}
                                    className="flex min-h-11 cursor-pointer items-center gap-2 rounded-full border border-foreground/20 pr-4 pl-2 font-medium has-checked:border-foreground has-checked:bg-(--brand-tint) has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                                >
                                    <input
                                        type="radio"
                                        name="color"
                                        className="sr-only"
                                        checked={color === value}
                                        onChange={() => setColor(value)}
                                    />
                                    <span
                                        aria-hidden
                                        className="size-7 rounded-full"
                                        style={{ backgroundColor: value }}
                                    />
                                    {name}
                                </label>
                            ))}
                        </div>
                    </fieldset>
                </div>
                <figure className="grid gap-3">
                    <div
                        className="overflow-hidden rounded-[2rem] bg-white shadow-float"
                        style={{ '--primary': color } as CSSProperties}
                    >
                        <p className="flex h-16 items-center justify-between gap-4 px-6 font-bold tracking-tight sm:text-xl">
                            Your company
                            <span aria-hidden className="flex gap-1.5">
                                <span className="h-1 w-6 rounded-full bg-primary" />
                                <span className="h-1 w-3 rounded-full bg-primary/40" />
                            </span>
                        </p>
                        <div className="aspect-[16/9]">
                            <IslandChart seed="Your island hopping trip" />
                        </div>
                        <div className="flex flex-wrap items-center justify-between gap-4 p-6">
                            <div>
                                <p className="text-xl font-bold tracking-tight sm:text-2xl">Your island hopping trip</p>
                                <p className="mt-1 text-muted-foreground">Sat, 7:00 AM. 5 seats left.</p>
                            </div>
                            <span className="flex min-h-12 items-center rounded-full bg-primary px-6 font-semibold text-white transition-colors">
                                Book
                            </span>
                        </div>
                    </div>
                    <figcaption className="px-2 text-muted-foreground">
                        An example. We draw the islands until you add your own photos.
                    </figcaption>
                </figure>
            </div>
        </Wide>
    );
}

const field = 'h-12 bg-white text-base text-foreground';

function Demonstration() {
    const form = useForm({ name: '', company: '', email: '', phone: '', message: '', website: '' });
    const { data, setData, errors } = form;

    return (
        <section id="demonstration" aria-labelledby="demonstration-title" className="scroll-mt-20 px-3 sm:px-4">
            <div className="rounded-[2rem] bg-primary text-primary-foreground">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-14 sm:px-8 sm:py-20 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)] lg:gap-16 lg:py-24">
                    <div className="grid content-start gap-6">
                        <h2
                            id="demonstration-title"
                            className="max-w-[11ch] text-[clamp(2.5rem,6.5vw,5rem)] font-bold leading-[0.98] tracking-[-0.04em]"
                        >
                            See it for yourself
                        </h2>
                        <p className="max-w-[40ch] text-lg leading-relaxed">
                            Tell us who you are, and we write to you to find a time. We show you Tourkada and answer
                            your questions.
                        </p>
                    </div>
                    {form.wasSuccessful ? (
                        <p role="status" className="self-center text-2xl font-semibold leading-snug sm:text-3xl">
                            Thank you. We have your request, and we write to you by email.
                        </p>
                    ) : (
                        <form
                            className="grid gap-5 rounded-3xl bg-white p-5 text-foreground sm:grid-cols-2 sm:p-8"
                            onSubmit={(event) => {
                                event.preventDefault();
                                form.post('/demonstration', {
                                    preserveState: true,
                                    preserveScroll: true,
                                    onError: focusFirstError,
                                });
                            }}
                        >
                            <Field id="name" label="Your name" error={errors.name}>
                                <Input
                                    id="name"
                                    className={field}
                                    required
                                    maxLength={100}
                                    autoComplete="name"
                                    aria-invalid={errors.name ? true : undefined}
                                    value={data.name}
                                    onChange={(event) => setData('name', event.target.value)}
                                />
                            </Field>
                            <Field id="company" label="Your company" error={errors.company}>
                                <Input
                                    id="company"
                                    className={field}
                                    required
                                    maxLength={150}
                                    autoComplete="organization"
                                    aria-invalid={errors.company ? true : undefined}
                                    value={data.company}
                                    onChange={(event) => setData('company', event.target.value)}
                                />
                            </Field>
                            <Field id="email" label="Email address" error={errors.email}>
                                <Input
                                    id="email"
                                    type="email"
                                    className={field}
                                    required
                                    maxLength={255}
                                    autoComplete="email"
                                    aria-invalid={errors.email ? true : undefined}
                                    value={data.email}
                                    onChange={(event) => setData('email', event.target.value)}
                                />
                            </Field>
                            <Field id="phone" label="Phone number (optional)" error={errors.phone}>
                                <Input
                                    id="phone"
                                    type="tel"
                                    className={field}
                                    maxLength={40}
                                    autoComplete="tel"
                                    aria-invalid={errors.phone ? true : undefined}
                                    value={data.phone}
                                    onChange={(event) => setData('phone', event.target.value)}
                                />
                            </Field>
                            <div className="sm:col-span-2">
                                <Field
                                    id="message"
                                    label="What would you like to see? (optional)"
                                    error={errors.message}
                                >
                                    <Textarea
                                        id="message"
                                        className="bg-white text-base"
                                        rows={3}
                                        maxLength={2_000}
                                        aria-invalid={errors.message ? true : undefined}
                                        value={data.message}
                                        onChange={(event) => setData('message', event.target.value)}
                                    />
                                </Field>
                            </div>
                            <div hidden>
                                <label htmlFor="website">Leave this empty</label>
                                <input
                                    id="website"
                                    tabIndex={-1}
                                    autoComplete="off"
                                    value={data.website}
                                    onChange={(event) => setData('website', event.target.value)}
                                />
                            </div>
                            <div className="flex flex-wrap items-center gap-x-6 gap-y-4 sm:col-span-2">
                                <Button type="submit" className="h-13 px-7 text-base" disabled={form.processing}>
                                    {form.processing ? 'Sending…' : 'Ask for a demonstration'}
                                </Button>
                                <p className="min-w-0 flex-1 basis-56 text-muted-foreground">
                                    We use this only to answer you, and delete it after 180 days.
                                </p>
                            </div>
                        </form>
                    )}
                </div>
            </div>
        </section>
    );
}
