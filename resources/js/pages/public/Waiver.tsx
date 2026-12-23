import { Link, useForm } from '@inertiajs/react';
import { Check } from 'lucide-react';
import { Field, FieldError } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { formatDateTime, formatDay } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';

interface WaiverGuest {
    id: number;
    name: string | null;
    signed_by: string | null;
    signed_at: string | null;
}

interface Props {
    /** The signed address of this page, which also takes the signature. */
    action: string;
    /** False once the trip is over or the booking isn't confirmed. */
    is_open: boolean;
    words: string;
    guests: WaiverGuest[];
    reference: string;
    title: string;
    departs_on: string;
}

export default function Waiver({ action, is_open, words, guests, reference, title, departs_on }: Props) {
    const signed = guests.filter((guest) => guest.signed_at);
    const waiting = guests.filter((guest) => !guest.signed_at);
    const isDone = is_open && waiting.length === 0;

    return (
        <SitePage
            title={isDone ? 'Everyone has signed' : is_open ? 'Read and sign' : 'You can’t sign now'}
            intro={`${title}, ${formatDay(departs_on)}.`}
        >
            <div className="mx-auto grid max-w-7xl gap-10 px-5 pt-10 text-lg sm:px-8">
                {!is_open && <p className="max-w-prose">The trip is over, or the booking isn’t confirmed any more.</p>}
                {signed.length > 0 && (
                    <ul className="grid max-w-prose gap-2 rounded-2xl bg-(--brand-tint) px-5 py-4">
                        {signed.map(({ id, name, signed_by, signed_at }) => (
                            <li key={id} className="flex gap-3">
                                <Check aria-hidden className="mt-1 size-5 shrink-0" />
                                <span className="min-w-0 break-words">
                                    <strong className="font-bold">{name}</strong>
                                    {signed_by && signed_by !== name ? `, signed by ${signed_by}` : ' signed'} on{' '}
                                    {formatDateTime(signed_at as string)}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
                {is_open && waiting.length > 0 && (
                    // The form starts again for whoever is next...
                    <Sign key={waiting.length} action={action} words={words} guests={waiting} reference={reference} />
                )}
                {isDone && (
                    <Button asChild variant="outline" className="h-12 w-fit px-5 text-base">
                        <Link href={`/my-booking?reference=${reference}`}>See my booking</Link>
                    </Button>
                )}
            </div>
        </SitePage>
    );
}

interface SignProps {
    action: string;
    words: string;
    guests: WaiverGuest[];
    reference: string;
}

function Sign({ action, words, guests, reference }: SignProps) {
    const named = guests.filter((guest) => guest.name !== null);
    const nameless = guests.length - named.length;
    const form = useForm({
        guests: named.length === 1 ? [named[0].id] : ([] as number[]),
        name: '',
        agreed: false,
        words,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid max-w-prose gap-8"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(action, { onError: focusFirstError });
            }}
        >
            <p className="whitespace-pre-line">{words}</p>
            {nameless > 0 && (
                <p>
                    {nameless === 1 ? 'One guest has' : `${nameless} guests have`} no name yet.{' '}
                    <Link href={`/my-booking?reference=${reference}`} className="font-semibold underline">
                        Add it to your booking
                    </Link>{' '}
                    so they can sign too.
                </p>
            )}
            {named.length > 0 && (
                <>
                    <fieldset id="guests" tabIndex={-1} className="grid gap-1">
                        <legend className="mb-1 font-bold">Who are you signing for?</legend>
                        {named.map((guest) => (
                            <Label key={guest.id} className="min-h-11 gap-3 text-lg font-normal">
                                <Checkbox
                                    className="size-5"
                                    checked={data.guests.includes(guest.id)}
                                    onCheckedChange={(checked) =>
                                        setData(
                                            'guests',
                                            checked === true
                                                ? [...data.guests, guest.id]
                                                : data.guests.filter((id) => id !== guest.id),
                                        )
                                    }
                                />
                                <span className="min-w-0 break-words">{guest.name}</span>
                            </Label>
                        ))}
                        <p className="text-base text-muted-foreground">
                            Adults sign for themselves. A parent or guardian signs for a child.
                        </p>
                        <FieldError message={errors.guests} />
                    </fieldset>
                    <Field
                        id="name"
                        label="Your full name"
                        hint="Typing it here is your signature."
                        error={errors.name}
                    >
                        <Input
                            id="name"
                            className="h-12 text-base"
                            autoComplete="name"
                            maxLength={150}
                            required
                            aria-invalid={errors.name ? true : undefined}
                            value={data.name}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                    </Field>
                    <div>
                        <Label className="min-h-11 items-start gap-3 text-lg font-normal">
                            <Checkbox
                                id="agreed"
                                className="mt-1 size-5"
                                checked={data.agreed}
                                aria-invalid={errors.agreed ? true : undefined}
                                onCheckedChange={(checked) => setData('agreed', checked === true)}
                            />
                            I have read this, I understand it and I agree
                        </Label>
                        <FieldError message={errors.agreed} />
                    </div>
                    <FieldError message={errors.status} />
                    <Button
                        type="submit"
                        className="h-14 w-fit px-7 text-base font-semibold"
                        disabled={form.processing}
                    >
                        Sign
                    </Button>
                </>
            )}
        </form>
    );
}
