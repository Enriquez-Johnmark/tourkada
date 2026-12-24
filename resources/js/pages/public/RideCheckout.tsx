import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { AcceptTerms, type CheckedCode, discountOn, HiddenField, PromoCode, Row } from '@/components/checkout';
import { Field, FieldError } from '@/components/field';
import { Pair } from '@/components/form-section';
import { GuestRequest } from '@/components/guest-request';
import { CurrencyNote, GuidePrice } from '@/components/guide-price';
import { RideDetailsFields } from '@/components/ride-details';
import { RidePrice } from '@/components/ride-price';
import { BackLink } from '@/components/site-page';
import { TourPicture } from '@/components/tour-picture';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDateTime, formatDay, formatPesos, formatTime, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { PackagePhoto, Ride, SharedProps, Terms as TermsShape } from '@/types';

/** What this guest typed for the ride there, for the way back. */
interface Known {
    first_name: string | null;
    last_name: string;
    email: string | null;
    contact_number: string | null;
    whatsapp_number: string | null;
    pickup_address: string | null;
    dropoff_address: string | null;
}

interface Props {
    photo: PackagePhoto | null;
    ride: Ride;
    day: string;
    time: string;
    guests: number;
    is_free: boolean;
    held_until: string | null;
    can_book: boolean;
    offers_news: boolean;
    known: Known | null;
    code: CheckedCode | null;
    offer: string;
    terms: TermsShape;
}

export default function RideCheckout(props: Props) {
    const { ride, day, time, guests, is_free, can_book } = props;
    const back = `/vans/${ride.slug}?day=${day}&guests=${guests}`;

    return (
        <SiteLayout>
            <div className="mx-auto grid max-w-7xl gap-3 px-5 pt-3 sm:px-8 sm:pt-6">
                <BackLink href={back} label="Back to the ride" />
                <h1 className="max-w-[22ch] text-[clamp(2.25rem,5vw,3.5rem)] font-bold leading-[1.02] tracking-[-0.035em]">
                    {ride.title}
                </h1>
                <p className="text-lg text-muted-foreground sm:text-xl">
                    {formatDay(day)}, {time && `${formatTime(time, ride.time_zone)}, `}
                    {plural(guests, 'guest')}
                </p>
            </div>
            {can_book && is_free ? (
                <CheckoutForm {...props} />
            ) : (
                <div className="mx-auto grid max-w-7xl gap-4 px-5 pt-12 text-lg sm:px-8">
                    <p>
                        {can_book
                            ? 'No van is free at this time any more.'
                            : "We don't take bookings on this site yet. Contact us to book."}
                    </p>
                    {can_book && (
                        <Button asChild className="h-12 w-fit px-6 text-base">
                            <Link href={back}>Choose another time</Link>
                        </Button>
                    )}
                </div>
            )}
        </SiteLayout>
    );
}

function CheckoutForm({ photo, ride, day, time, guests, held_until, offers_news, known, code, offer, terms }: Props) {
    const { site } = usePage<SharedProps>().props;
    const form = useForm(`van-${ride.slug}-${day}-${time}`, {
        first_name: known?.first_name ?? '',
        last_name: known?.last_name ?? '',
        email: known?.email ?? '',
        contact_number: known?.contact_number ?? '',
        whatsapp_number: known?.whatsapp_number ?? '',
        pickup_address: known?.pickup_address ?? '',
        dropoff_address: known?.dropoff_address ?? '',
        flight_number: '',
        guest_request: '',
        affiliate_code: code?.text ?? '',
        accepts_terms: false,
        wants_news: false,
        website: '',
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const [isChecking, setIsChecking] = useState(false);
    const typedCode = data.affiliate_code.trim();
    const usedCode = code && code.text === typedCode ? code : null;
    const discount = discountOn(ride.price_centavos, usedCode?.discount);
    const total = ride.price_centavos - discount;
    const text = (name: 'first_name' | 'last_name' | 'email' | 'contact_number' | 'whatsapp_number') => ({
        id: name,
        className: 'h-11 text-base',
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });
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
                form.post(`/vans/${ride.slug}/book${window.location.search}`, {
                    preserveScroll: 'errors',
                    onError: focusFirstError,
                });
            }}
        >
            <div className="grid min-w-0 content-start gap-12">
                {known && (
                    <p role="status" className="rounded-2xl bg-(--brand-tint) px-5 py-4 text-lg">
                        We filled in your details from the ride there. Check the two places, and add your flight if you
                        have one.
                    </p>
                )}
                <fieldset className="grid min-w-0 gap-5">
                    <legend className="contents">
                        <span className="font-display text-2xl font-bold tracking-tight">Where to?</span>
                    </legend>
                    <RideDetailsFields
                        data={data}
                        onChange={(changes) => setData({ ...data, ...changes })}
                        errors={errors}
                        byHours={ride.goes_to === null}
                    />
                </fieldset>
                <fieldset className="grid min-w-0 gap-5">
                    <legend className="contents">
                        <span className="font-display text-2xl font-bold tracking-tight">Who do we pick up?</span>
                    </legend>
                    <Pair>
                        <Field
                            id="last_name"
                            label="Last name"
                            hint="If you have one name, write it here."
                            error={errors.last_name}
                        >
                            <Input {...text('last_name')} required maxLength={100} autoComplete="family-name" />
                        </Field>
                        <Field id="first_name" label="First name (optional)" error={errors.first_name}>
                            <Input {...text('first_name')} maxLength={100} autoComplete="given-name" />
                        </Field>
                        <Field
                            id="email"
                            label="Email"
                            hint="We send your booking to this address."
                            error={errors.email}
                        >
                            <Input {...text('email')} type="email" required maxLength={255} autoComplete="email" />
                        </Field>
                        <Field
                            id="contact_number"
                            label="Contact number"
                            hint="With the country code, such as +63 917 555 0101. The driver may call you."
                            error={errors.contact_number}
                        >
                            <Input {...text('contact_number')} type="tel" required maxLength={40} autoComplete="tel" />
                        </Field>
                        <Field id="whatsapp_number" label="WhatsApp number (optional)" error={errors.whatsapp_number}>
                            <Input {...text('whatsapp_number')} type="tel" maxLength={40} autoComplete="off" />
                        </Field>
                    </Pair>
                    <GuestRequest
                        value={data.guest_request}
                        onChange={(request) => setData('guest_request', request)}
                        error={errors.guest_request}
                        hint="Such as a child seat or large bags. The driver reads this too."
                        className="min-h-28 text-base"
                    />
                </fieldset>
                <AcceptTerms
                    terms={terms}
                    accepts={data.accepts_terms}
                    onAccept={(accepts) => setData('accepts_terms', accepts)}
                    news={offers_news ? data.wants_news : null}
                    onNews={(wants) => setData('wants_news', wants)}
                    error={errors.accepts_terms}
                />
                <HiddenField value={data.website} onChange={(website) => setData('website', website)} />
            </div>

            <aside className="grid content-start gap-6 rounded-3xl border bg-white p-5 shadow-float sm:p-6 lg:sticky lg:top-24 lg:self-start">
                {photo && (
                    <TourPicture photo={photo} title={ride.title} sizes="22rem" className="aspect-[2/1] rounded-2xl" />
                )}
                <div className="grid gap-1">
                    <h2 className="text-2xl font-bold tracking-tight">Your ride</h2>
                    <p className="font-medium">{ride.title}</p>
                    <p>
                        {formatDay(day)}, pick-up at {formatTime(time, ride.time_zone)}
                    </p>
                    <p>{plural(guests, 'guest')}</p>
                </div>
                <PromoCode
                    value={data.affiliate_code}
                    onChange={(code) => {
                        form.clearErrors('affiliate_code');
                        setData('affiliate_code', code);
                    }}
                    onCheck={checkCode}
                    isChecking={isChecking}
                    used={usedCode}
                    error={errors.affiliate_code}
                />
                <dl className="grid gap-2">
                    <Row label="The whole van" value={formatPesos(ride.price_centavos)} />
                    {discount > 0 && <Row label="Discount" value={`−${formatPesos(discount)}`} />}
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
                <RidePrice ride={ride} />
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
                            errors.time ??
                            errors.guests ??
                            (form.hasErrors ? 'Not sent. Check the marked fields.' : undefined)
                        }
                    />
                    {held_until && (
                        <p className="text-sm text-muted-foreground">
                            You pay nothing on this page. We hold the van until {formatDateTime(held_until)}
                            {site.has.payments
                                ? ', and show you how to pay next.'
                                : ' and write to you when your booking is confirmed, with how to pay.'}
                        </p>
                    )}
                </div>
            </aside>
        </form>
    );
}
