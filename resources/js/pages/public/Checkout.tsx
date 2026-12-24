import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import { ExtraChoices, priceOfExtras } from '@/components/extra-choices';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { emptyGuest, GuestFields, type GuestFieldsData } from '@/components/guest-fields';
import { GuestRequest } from '@/components/guest-request';
import { CurrencyNote, GuidePrice } from '@/components/guide-price';
import { BackLink } from '@/components/site-page';
import { Terms } from '@/components/terms';
import { seatsText, tripTimes } from '@/components/tour-dates';
import { TourPicture } from '@/components/tour-picture';
import { PickupChoice, pickupText } from '@/components/pickups';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDateTime, formatDiscount, formatPesos, plural, rateName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { FeesOnTheDay } from '@/components/local-fees';
import type {
    Discount,
    Extra,
    LocalFee,
    PackagePhoto,
    Rate,
    SaleDate,
    SharedProps,
    Terms as TermsShape,
    Pickup,
} from '@/types';

type CheckoutGuest = GuestFieldsData & { rate_name: string | null } & Chosen;

interface Chosen {
    /** The names of the extras. The lead guest has those for the whole booking. */
    extras: string[];
}

interface CheckedCode {
    text: string;
    is_known: boolean;
    discount: Discount | null;
}

interface Props {
    photo: PackagePhoto | null;
    pickups: Pickup[];
    tour: { slug: string; title: string; meeting_point: string | null };
    /** The boat that the group books for itself. */
    boat: { slug: string; name: string; included_guests: number } | null;
    date: SaleDate;
    /** How many places the form starts with. */
    guests: number;
    can_book: boolean;
    held_until: string;
    offers_news: boolean;
    max_guests: number;
    /** The guest came with the link to a trip for only their group. */
    is_private: boolean;
    rates: Rate[];
    extras: Extra[];
    local_fees: LocalFee[];
    code: CheckedCode | null;
    offer: string;
    terms: TermsShape;
    countries: string[];
}

const newGuest = { ...emptyGuest, rate_name: null, extras: [] } as unknown as CheckoutGuest;

export default function Checkout(props: Props) {
    const { tour, boat, date, can_book, is_private } = props;

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-3 px-5 pt-3 sm:px-8 sm:pt-6">
                {boat ? (
                    <BackLink href={`/boats/${boat.slug}?trip=${tour.slug}`} label="Back to the boat" />
                ) : (
                    <BackLink
                        href={`/tours/${tour.slug}`}
                        label={is_private ? 'Read about the trip' : 'Back to the trip'}
                    />
                )}
                <h1 className="max-w-[22ch] text-[clamp(2.25rem,5vw,3.5rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                    Book {boat ? boat.name : tour.title}
                </h1>
                <p className="text-lg text-muted-foreground sm:text-xl">
                    {is_private && 'A private trip for your group. '}
                    {boat && `Only for your group. ${tour.title}. `}
                    {tripTimes(date)}
                </p>
            </div>
            {can_book && date.availability === 'open' ? (
                <CheckoutForm {...props} />
            ) : (
                <div className="mx-auto grid max-w-7xl gap-4 px-5 pt-12 text-lg sm:px-8">
                    <p>
                        {can_book
                            ? boat
                                ? "The boat isn't free on this day any more."
                                : `You can't book this date now. ${seatsText(date)}.`
                            : "We don't take bookings on this site yet. Contact us to book."}
                    </p>
                    {can_book && date.availability === 'full' && (
                        <Button asChild className="h-12 w-fit px-6 text-base">
                            <Link href={`/waiting-list/${date.id}`}>Tell me when seats are free</Link>
                        </Button>
                    )}
                    <Link
                        href={boat ? `/boats/${boat.slug}?trip=${tour.slug}` : `/tours/${tour.slug}`}
                        className="flex min-h-11 w-fit items-center font-medium text-primary underline underline-offset-4"
                    >
                        {boat ? 'See the free days' : 'See the other dates'}
                    </Link>
                </div>
            )}
        </SiteLayout>
    );
}

function CheckoutForm({
    photo,
    tour,
    boat,
    date,
    guests: places,
    pickups,
    held_until,
    offers_news,
    max_guests,
    rates,
    extras,
    local_fees,
    code,
    offer,
    terms,
    countries,
}: Props) {
    const { site } = usePage<SharedProps>().props;
    const form = useForm(boat ? `checkout-${boat.slug}-${tour.slug}-${date.departs_on}` : `checkout-${date.id}`, {
        guests: Array.from({ length: places }, () => newGuest),
        emergency_contact_name: '',
        emergency_contact_number: '',
        guest_request: '',
        pickup_place: '',
        affiliate_code: code?.text ?? '',
        accepts_terms: false,
        wants_news: false,
        website: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const [isChecking, setIsChecking] = useState(false);
    const pickup = pickups.find(({ place }) => place === data.pickup_place);
    const typedCode = data.affiliate_code.trim();
    const usedCode = code && code.text === typedCode ? code : null;
    const lines = data.guests.map((guest, index) => {
        // The first guest carries the price of the boat, as `Departure::boat_rate` does on the server...
        const rate = boat
            ? rates[index === 0 ? 0 : index < boat.included_guests ? 1 : 2]
            : rates.find(({ name }) => name === guest.rate_name);
        const price = rate?.price_centavos ?? 0;

        return { price, off: discountOn(price, usedCode?.discount) };
    });
    const added = data.guests.reduce((sum, guest) => sum + priceOfExtras(extras, guest.extras), 0);
    const seats = lines.reduce((sum, { price }) => sum + price, 0);
    const discount = lines.reduce((sum, { off }) => sum + off, 0);
    const total = seats - discount + added;
    const forGuest = extras.filter((extra) => extra.per === 'guest');
    const forEveryone = extras.filter((extra) => extra.per === 'booking');
    const canAdd = data.guests.length < Math.min(max_guests, date.seats_left);

    const changeGuest = (index: number, changes: Partial<GuestFieldsData & { rate_name: string | null }> | Chosen) =>
        setData(
            'guests',
            data.guests.map((guest, other) => (other === index ? ({ ...guest, ...changes } as CheckoutGuest) : guest)),
        );
    const checkCode = () => {
        if (typedCode !== (code?.text ?? '')) {
            router.reload({
                only: ['code'],
                data: { code: typedCode || undefined },
                onStart: () => setIsChecking(true),
                onFinish: () => setIsChecking(false),
            });
        }
    };

    return (
        <form
            className="mx-auto grid max-w-7xl gap-12 px-5 pt-12 sm:px-8 lg:grid-cols-[minmax(0,46rem)_24rem] lg:justify-between lg:gap-16"
            onSubmit={(event) => {
                event.preventDefault();

                // The price they see has to be the price they get...
                if (typedCode && !usedCode) {
                    checkCode();
                    form.setError('affiliate_code', 'Check the total with this code, then send your booking.');

                    return;
                }

                form.transform((values) => ({
                    ...values,
                    affiliate_code: usedCode?.is_known ? typedCode : null,
                    offer,
                    total_centavos: total,
                }));
                form.post(`${boat ? `/boats/${boat.slug}/book` : `/book/${date.id}`}${window.location.search}`, {
                    preserveScroll: 'errors',
                    onError: focusFirstError,
                });
            }}
        >
            <div className="grid min-w-0 content-start gap-12">
                {data.guests.map((guest, index) => (
                    <fieldset key={index} className="grid min-w-0 gap-5">
                        <legend className="contents">
                            <span className="flex flex-wrap items-baseline justify-between gap-x-4">
                                <span className="font-display text-2xl font-bold tracking-tight">
                                    {index === 0 ? 'Who is booking?' : `Guest ${index + 1}`}
                                </span>
                            </span>
                        </legend>
                        {index === 0 && (
                            <p className="max-w-prose text-muted-foreground">
                                This is the lead guest, who travels too. We write to this person about the booking.
                            </p>
                        )}
                        {!boat && rates.length > 1 && (
                            <Field
                                id={`guests.${index}.rate_name`}
                                label="Price"
                                error={errors[`guests.${index}.rate_name`]}
                            >
                                <select
                                    id={`guests.${index}.rate_name`}
                                    value={guest.rate_name ?? ''}
                                    onChange={(event) => changeGuest(index, { rate_name: event.target.value || null })}
                                    className="h-11 w-full rounded-xl border border-input bg-transparent px-3 text-base shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                >
                                    {rates.map((rate) => (
                                        <option key={rate.name ?? ''} value={rate.name ?? ''}>
                                            {rateName(rate.name)}: {formatPesos(rate.price_centavos)}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        )}
                        <GuestFields
                            prefix={`guests.${index}.`}
                            data={guest}
                            onChange={(changes) => changeGuest(index, changes)}
                            errors={errors}
                            countries={countries}
                            isLead={index === 0}
                        />
                        <ExtraChoices
                            legend={
                                index === 0 ? 'Add for yourself (optional)' : `Add for guest ${index + 1} (optional)`
                            }
                            extras={forGuest}
                            chosen={guest.extras}
                            onChange={(chosen) => changeGuest(index, { extras: chosen })}
                        />
                        {index > 0 && (
                            <Button
                                type="button"
                                variant="outline"
                                className="h-11 w-fit"
                                onClick={() =>
                                    setData(
                                        'guests',
                                        data.guests.filter((_, other) => other !== index),
                                    )
                                }
                            >
                                Remove guest {index + 1}
                            </Button>
                        )}
                    </fieldset>
                ))}
                <div className="grid gap-2">
                    {canAdd ? (
                        <Button
                            type="button"
                            variant="outline"
                            className="h-12 w-fit px-5 text-base"
                            onClick={() => setData('guests', [...data.guests, newGuest])}
                        >
                            <Plus />
                            Add another guest
                        </Button>
                    ) : (
                        <p>
                            {boat
                                ? `At most ${plural(max_guests, 'guest')} can come on this trip.`
                                : date.seats_left <= data.guests.length
                                  ? 'These are the last seats on this date.'
                                  : `You can book for ${max_guests} guests here.`}{' '}
                            <a href="#contact" className="underline">
                                Contact us
                            </a>{' '}
                            for a larger group.
                        </p>
                    )}
                    <FieldError message={errors.guests ?? errors.seats} />
                </div>

                {forEveryone.length > 0 && (
                    <section aria-labelledby="for-everyone" className="grid min-w-0 gap-5">
                        <h2 id="for-everyone" className="text-2xl font-bold tracking-tight">
                            For your whole group
                        </h2>
                        <ExtraChoices
                            legend="Add for everyone (optional)"
                            extras={forEveryone}
                            chosen={data.guests[0].extras}
                            onChange={(chosen) => changeGuest(0, { extras: chosen })}
                        />
                    </section>
                )}

                <fieldset className="grid min-w-0 gap-5">
                    <legend className="contents">
                        <span className="font-display text-2xl font-bold tracking-tight">Emergency contact</span>
                    </legend>
                    <p className="max-w-prose text-muted-foreground">Someone we can call who isn't on the trip.</p>
                    <Pair>
                        <Field id="emergency_contact_name" label="Name" error={errors.emergency_contact_name}>
                            <Input
                                id="emergency_contact_name"
                                className="h-11 text-base"
                                required
                                maxLength={150}
                                autoComplete="off"
                                aria-invalid={errors.emergency_contact_name ? true : undefined}
                                value={data.emergency_contact_name}
                                onChange={(event) => setData('emergency_contact_name', event.target.value)}
                            />
                        </Field>
                        <Field
                            id="emergency_contact_number"
                            label="Contact number"
                            error={errors.emergency_contact_number}
                        >
                            <Input
                                id="emergency_contact_number"
                                type="tel"
                                className="h-11 text-base"
                                required
                                maxLength={40}
                                autoComplete="off"
                                aria-invalid={errors.emergency_contact_number ? true : undefined}
                                value={data.emergency_contact_number}
                                onChange={(event) => setData('emergency_contact_number', event.target.value)}
                            />
                        </Field>
                    </Pair>
                </fieldset>

                <fieldset className="grid min-w-0 gap-5">
                    <legend className="contents">
                        <span className="font-display text-2xl font-bold tracking-tight">Anything we should know?</span>
                    </legend>
                    <PickupChoice
                        pickups={pickups}
                        departsOn={date.departs_on}
                        value={data.pickup_place}
                        onChange={(place) => setData('pickup_place', place)}
                        error={errors.pickup_place}
                    />
                    <GuestRequest
                        value={data.guest_request}
                        onChange={(text) => setData('guest_request', text)}
                        error={errors.guest_request}
                        className="min-h-28 text-base"
                    />
                </fieldset>

                <section aria-labelledby="terms" className="grid gap-5">
                    <h2 id="terms" className="text-2xl font-bold tracking-tight">
                        Terms
                    </h2>
                    <Terms terms={terms} />
                    <div className="grid gap-2">
                        <label className="flex min-h-11 items-start gap-3 py-2 font-medium">
                            <input
                                type="checkbox"
                                required
                                className="mt-0.5 size-5 shrink-0 accent-primary"
                                checked={data.accepts_terms}
                                aria-invalid={errors.accepts_terms ? true : undefined}
                                onChange={(event) => setData('accepts_terms', event.target.checked)}
                            />
                            I accept these terms and the fees for cancelling.
                        </label>
                        <FieldError message={errors.accepts_terms} />
                        {offers_news && (
                            <label className="flex min-h-11 items-start gap-3 py-2">
                                <input
                                    type="checkbox"
                                    className="mt-0.5 size-5 shrink-0 accent-primary"
                                    checked={data.wants_news}
                                    onChange={(event) => setData('wants_news', event.target.checked)}
                                />
                                <span>
                                    Email me new trips and offers too.
                                    <span className="block text-muted-foreground">
                                        You don't have to. We ask you once more by email first.
                                    </span>
                                </span>
                            </label>
                        )}
                    </div>
                </section>
                {/* People never see this field, so whoever fills it in is a program... */}
                <div aria-hidden="true" className="absolute -left-[999rem]">
                    <label>
                        Website
                        <input
                            tabIndex={-1}
                            autoComplete="off"
                            value={data.website}
                            onChange={(event) => setData('website', event.target.value)}
                        />
                    </label>
                </div>
            </div>

            <aside className="grid content-start gap-6 rounded-3xl border bg-white p-5 shadow-float sm:p-6 lg:sticky lg:top-24 lg:self-start">
                <TourPicture photo={photo} title={tour.title} sizes="22rem" className="aspect-[2/1] rounded-2xl" />
                <div className="grid gap-1">
                    <h2 className="text-2xl font-bold tracking-tight">Your booking</h2>
                    <p className="font-medium">
                        {boat && `${boat.name}, `}
                        {tour.title}
                    </p>
                    <p>{tripTimes(date)}</p>
                    {pickup ? (
                        <p>Pick-up: {pickupText(pickup, date.departs_on)}</p>
                    ) : (
                        tour.meeting_point && <p>{tour.meeting_point}</p>
                    )}
                </div>
                <Field id="affiliate_code" label="Promo code (optional)" error={errors.affiliate_code}>
                    <Input
                        id="affiliate_code"
                        className="h-11 bg-white text-base uppercase"
                        maxLength={20}
                        autoComplete="off"
                        autoCapitalize="characters"
                        value={data.affiliate_code}
                        onChange={(event) => {
                            form.clearErrors('affiliate_code');
                            setData('affiliate_code', event.target.value.toUpperCase());
                        }}
                        onBlur={checkCode}
                    />
                    <p role="status" className="text-sm">
                        {isChecking ? 'Checking the code…' : usedCode ? codeText(usedCode) : null}
                    </p>
                </Field>
                <dl className="grid gap-2">
                    {boat ? (
                        <BoatRows boat={boat} rates={rates} guests={data.guests.length} />
                    ) : (
                        <Row label={plural(data.guests.length, 'guest')} value={formatPesos(seats)} />
                    )}
                    {discount > 0 && <Row label="Discount" value={`−${formatPesos(discount)}`} />}
                    {added > 0 && <Row label="Extras" value={formatPesos(added)} />}
                    <div className="flex items-baseline justify-between gap-4 border-t pt-3">
                        <dt className="font-medium">Total</dt>
                        <dd className="grid justify-items-end" aria-live="polite">
                            <span className="font-display text-2xl font-bold tabular-nums">{formatPesos(total)}</span>
                            <GuidePrice centavos={total} />
                        </dd>
                    </div>
                </dl>
                <p className="text-sm text-muted-foreground empty:hidden">
                    <CurrencyNote />
                </p>
                <FeesOnTheDay fees={local_fees} guests={data.guests.length} />
                <div className="grid gap-3">
                    <Button
                        type="submit"
                        className="h-14 text-base font-semibold"
                        disabled={form.processing || isChecking}
                    >
                        {form.processing ? 'Sending…' : 'Send booking'}
                    </Button>
                    <FieldError
                        message={
                            errors.status ??
                            errors.day ??
                            errors.extras ??
                            (form.hasErrors ? 'Not sent. Check the marked fields.' : undefined)
                        }
                    />
                    <p className="text-sm text-muted-foreground">
                        You pay nothing on this page. We hold {boat ? 'the boat' : 'your seats'} until{' '}
                        {formatDateTime(held_until)}
                        {site.has.payments
                            ? ', and show you how to pay next.'
                            : ' and write to you when your booking is confirmed, with how to pay.'}
                    </p>
                </div>
            </aside>
        </form>
    );
}

interface BoatRowsProps {
    boat: NonNullable<Props['boat']>;
    rates: Rate[];
    guests: number;
}

function BoatRows({ boat, rates, guests }: BoatRowsProps) {
    const extra = Math.max(guests - boat.included_guests, 0);

    return (
        <>
            <Row
                label={`The boat, for up to ${plural(boat.included_guests, 'guest')}`}
                value={formatPesos(rates[0].price_centavos)}
            />
            {extra > 0 && (
                <Row label={plural(extra, 'extra guest')} value={formatPesos(rates[2].price_centavos * extra)} />
            )}
        </>
    );
}

function Row({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-baseline justify-between gap-4">
            <dt>{label}</dt>
            <dd className="tabular-nums">{value}</dd>
        </div>
    );
}

function codeText({ is_known, discount }: CheckedCode): string {
    if (!is_known) {
        return "This code isn't valid, or its promotion has ended. Correct it, or book without it.";
    }

    return discount ? `${formatDiscount(discount)} for each guest.` : 'Thank you. This code gives no discount today.';
}

/** The same sum as `Discount::off` on the server, which checks the total. */
function discountOn(price: number, discount: Discount | null | undefined): number {
    if (!discount) {
        return 0;
    }

    return discount.kind === 'percent' ? Math.floor((price * discount.amount) / 100) : Math.min(discount.amount, price);
}
