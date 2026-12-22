import { Link, useForm, usePage } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Export({ minutes }: { minutes: number }) {
    const { download_url } = usePage().flash;

    return (
        <PortalLayout
            title="Download your data"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <div className="grid max-w-prose gap-3">
                <p>
                    One zip file with a spreadsheet for each kind of record: staff, packages, schedules, departures,
                    bookings, guests, the audit log and your settings.
                </p>
                <p>
                    It holds every guest's birthday, address and phone number. Keep it somewhere safe, and delete it
                    when you no longer need it. The audit log shows who made it.
                </p>
            </div>
            {typeof download_url === 'string' ? (
                <div role="status" className="grid justify-items-start gap-3">
                    <p>Your link is ready. It works for {minutes} minutes.</p>
                    <Button asChild>
                        <a href={download_url}>Download the file</a>
                    </Button>
                </div>
            ) : (
                <AskForLink />
            )}
        </PortalLayout>
    );
}

function AskForLink() {
    const form = useForm({ current_password: '' });

    return (
        <form
            className="grid max-w-sm gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/settings/export', { onFinish: () => form.reset() });
            }}
        >
            <Field id="current_password" label="Current password" error={form.errors.current_password}>
                <Input
                    id="current_password"
                    type="password"
                    autoComplete="current-password"
                    required
                    aria-invalid={form.errors.current_password ? true : undefined}
                    value={form.data.current_password}
                    onChange={(event) => form.setData('current_password', event.target.value)}
                />
            </Field>
            <div>
                <Button type="submit" disabled={form.processing}>
                    Make a download link
                </Button>
            </div>
        </form>
    );
}
