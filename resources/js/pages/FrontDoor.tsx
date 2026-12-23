import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { AuthLayout } from '@/layouts/auth-layout';

export default function FrontDoor({ domain }: { domain: string }) {
    const { data, setData, post, processing, errors } = useForm({ company: '' });

    return (
        <AuthLayout title="Find your company" description="Staff sign in at their own company's address.">
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    post('/sign-in');
                }}
            >
                <Field id="company" label="Company address" error={errors.company}>
                    <div className="flex items-center gap-2">
                        <Input
                            id="company"
                            required
                            autoFocus
                            autoCapitalize="none"
                            spellCheck={false}
                            value={data.company}
                            onChange={(event) => setData('company', event.target.value)}
                        />
                        <span className="text-sm text-muted-foreground">.{domain}</span>
                    </div>
                </Field>
                <Button type="submit" disabled={processing}>
                    Continue
                </Button>
            </form>
        </AuthLayout>
    );
}
