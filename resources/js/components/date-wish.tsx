import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';

interface Props {
    /** The trip's part of the address. */
    slug: string;
    /** When the company thinks it will run. */
    expected: string | null;
    /** Whether the page shows dates that nobody can book. */
    hasDates: boolean;
}

/** For a trip that has no date to book: a way to hear about the first one. */
export function DateWish({ slug, expected, hasDates }: Props) {
    const form = useForm({ email: '', website: '' });
    const { data, setData, errors } = form;

    if (form.wasSuccessful) {
        return (
            <p role="status" className="max-w-prose rounded-3xl bg-(--brand-panel) p-6 text-lg">
                We'll write to {data.email} once there is a date.
            </p>
        );
    }

    return (
        <form
            className="grid max-w-xl gap-5 rounded-3xl bg-(--brand-panel) p-6 sm:p-8"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/tours/${slug}/date-wishes`, {
                    preserveState: true,
                    preserveScroll: true,
                    onError: focusFirstError,
                });
            }}
        >
            <p className="text-lg">
                {hasDates ? 'None of these dates can be booked. ' : 'The date isn’t decided yet. '}
                {expected && <strong className="font-semibold">We plan it for {expected}. </strong>}
                Leave your email address, and we write to you when there is a date.
            </p>
            <Field
                id="wish-email"
                label="Email address"
                hint="We write once, only about this trip, and then delete your address."
                error={errors.email}
            >
                <Input
                    id="wish-email"
                    type="email"
                    className="h-12 bg-white text-base"
                    required
                    maxLength={255}
                    autoComplete="email"
                    aria-invalid={errors.email ? true : undefined}
                    value={data.email}
                    onChange={(event) => setData('email', event.target.value)}
                />
            </Field>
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
            <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                {form.processing ? 'Sending…' : 'Tell me the date'}
            </Button>
        </form>
    );
}
