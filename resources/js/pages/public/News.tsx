import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { focusFirstError } from '@/lib/forms';

/** Where someone asks for the company's news. They say yes again from their inbox. */
export default function News() {
    const form = useForm({ email: '', website: '' });
    const { data, setData, errors } = form;

    if (form.wasSuccessful) {
        return (
            <SitePage title="Look in your inbox">
                <p role="status" className="mx-auto max-w-7xl px-5 pt-8 text-lg sm:px-8">
                    <span className="block max-w-prose">
                        We sent you an email with one question. Say yes there, and you get our news. Is it missing? Look
                        in your spam folder.
                    </span>
                </p>
            </SitePage>
        );
    }

    return (
        <SitePage title="News by email" intro="New trips and offers, now and then.">
            <form
                className="mx-auto grid max-w-7xl gap-6 px-5 pt-8 sm:px-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/news', { preserveState: true, onError: focusFirstError });
                }}
            >
                <div className="max-w-xl">
                    <Field
                        id="email"
                        label="Email address"
                        hint="We use it only for this. One press in any of our emails stops them."
                        error={errors.email}
                    >
                        <Input
                            id="email"
                            type="email"
                            className="h-12 text-base"
                            required
                            maxLength={255}
                            autoComplete="email"
                            aria-invalid={errors.email ? true : undefined}
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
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
                <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                    {form.processing ? 'Sending…' : 'Send me news'}
                </Button>
            </form>
        </SitePage>
    );
}
