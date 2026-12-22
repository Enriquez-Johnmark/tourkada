import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';

export default function FindBooking({ reference }: { reference: string }) {
    const form = useForm({ reference, last_name: '' });
    const { data, setData, errors } = form;

    return (
        <SitePage title="Find your booking" intro="Your reference is in the email we sent when you booked.">
            <form
                className="mx-auto grid max-w-7xl gap-6 px-5 pt-12 sm:px-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/my-booking', { onError: focusFirstError });
                }}
            >
                <div className="grid max-w-md gap-6">
                    <Field id="reference" label="Booking reference" error={errors.reference}>
                        <Input
                            id="reference"
                            className="h-12 font-display text-xl font-bold tracking-[0.06em] uppercase"
                            required
                            maxLength={20}
                            autoComplete="off"
                            autoCapitalize="characters"
                            spellCheck={false}
                            aria-invalid={errors.reference ? true : undefined}
                            value={data.reference}
                            onChange={(event) => setData('reference', event.target.value.toUpperCase())}
                        />
                    </Field>
                    <Field
                        id="last_name"
                        label="Last name"
                        hint="Of any guest on the booking."
                        error={errors.last_name}
                    >
                        <Input
                            id="last_name"
                            className="h-12 text-base"
                            required
                            maxLength={100}
                            autoComplete="family-name"
                            aria-invalid={errors.last_name ? true : undefined}
                            value={data.last_name}
                            onChange={(event) => setData('last_name', event.target.value)}
                        />
                    </Field>
                    <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                        {form.processing ? 'Looking…' : 'Find my booking'}
                    </Button>
                    <p>
                        Lost your reference?{' '}
                        <a href="#contact" className="font-medium text-primary underline underline-offset-4">
                            Contact us
                        </a>
                        , and we look it up.
                    </p>
                </div>
            </form>
        </SitePage>
    );
}
