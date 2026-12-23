import { Link, useForm } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { Field, FieldError } from '@/components/field';
import { RadioChoice } from '@/components/radio-choice';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDateTime, formatDay } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import { pictureTypes } from '@/lib/pictures';

type Kind = 'incident' | 'item' | 'other';

interface Report {
    id: number;
    kind: Kind;
    body: string;
    has_photo: boolean;
    author_name: string;
    created_at: string;
    resolved_at: string | null;
    resolved_by: string | null;
}

interface Props {
    trip: { id: number; title: string; departs_on: string };
    reports: Report[];
    /** The day of the trip has come. */
    is_open: boolean;
    is_manager: boolean;
}

const kinds: Record<Kind, { title: string; hint: string }> = {
    incident: {
        title: 'An incident',
        hint: 'Somebody was hurt or in danger, or something broke. We email the office now.',
    },
    item: { title: 'Something lost or found', hint: 'Say what it is and where you left it.' },
    other: { title: 'Something else', hint: 'What the office or the next guide should know.' },
};

export default function Reports({ trip, reports, is_open, is_manager }: Props) {
    return (
        <PortalLayout
            title="Trip report"
            actions={
                <Button variant="outline" asChild>
                    <Link href={is_manager ? `/departures/${trip.id}/edit` : `/departures/${trip.id}/check-in`}>
                        {is_manager ? 'Back to departure' : 'Back to check-in'}
                    </Link>
                </Button>
            }
        >
            <div>
                <p className="text-lg font-semibold">{trip.title}</p>
                <p>{formatDay(trip.departs_on)}</p>
            </div>
            {is_open ? (
                <NewReport path={`/departures/${trip.id}/reports`} />
            ) : (
                <p>You can write this from the day of the trip.</p>
            )}
            {reports.length > 0 && (
                <section aria-labelledby="reported" className="grid gap-3">
                    <h2 id="reported" className="font-semibold">
                        Reported
                    </h2>
                    <ul className="divide-y rounded-lg border bg-card">
                        {reports.map((report) => (
                            <Entry key={report.id} report={report} canResolve={is_manager} />
                        ))}
                    </ul>
                </section>
            )}
        </PortalLayout>
    );
}

function Entry({ report, canResolve }: { report: Report; canResolve: boolean }) {
    const { id, kind, body, has_photo, author_name, created_at, resolved_at, resolved_by } = report;
    const photo = `/trip-reports/${id}/photo`;

    return (
        <li className="grid gap-3 px-4 py-4">
            <div>
                <h3 className="font-semibold">{kinds[kind].title}</h3>
                <p className="text-sm text-muted-foreground">
                    {author_name}, {formatDateTime(created_at)}
                </p>
            </div>
            <p className="max-w-prose break-words whitespace-pre-wrap">{body}</p>
            {has_photo && (
                <a href={photo} target="_blank" rel="noreferrer" className="w-fit">
                    <img
                        src={photo}
                        alt={`Photo with the report of ${author_name}. Opens in full.`}
                        className="max-h-64 rounded-md bg-muted"
                    />
                </a>
            )}
            {resolved_at && (
                <p className="text-sm">
                    Dealt with by {resolved_by}, {formatDateTime(resolved_at)}
                </p>
            )}
            {canResolve && (
                <div className="flex flex-wrap gap-2">
                    {!resolved_at && (
                        <Button variant="outline" asChild>
                            <Link href={`/trip-reports/${id}/resolution`} method="post" as="button" preserveScroll>
                                Mark as dealt with
                            </Link>
                        </Button>
                    )}
                    <ConfirmButton
                        label="Delete"
                        title="Delete this report?"
                        description={
                            has_photo ? 'Its words and photo are gone for good.' : 'Its words are gone for good.'
                        }
                        href={`/trip-reports/${id}`}
                        method="delete"
                    />
                </div>
            )}
        </li>
    );
}

function NewReport({ path }: { path: string }) {
    const form = useForm<{ kind: Kind | ''; body: string; photo: File | null }>({ kind: '', body: '', photo: null });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(path, {
                    onError: focusFirstError,
                    onSuccess: () => form.reset(),
                    onNetworkError: () => {
                        form.setError('body', 'Not sent. Check your signal and try again. Your words are still here.');

                        return false;
                    },
                });
            }}
        >
            <fieldset id="kind" tabIndex={-1}>
                <legend className="mb-1 font-semibold">What do you want to tell the office?</legend>
                {(Object.keys(kinds) as Kind[]).map((kind) => (
                    <RadioChoice
                        key={kind}
                        name="kind"
                        checked={data.kind === kind}
                        onSelect={() => setData('kind', kind)}
                        title={kinds[kind].title}
                    >
                        {kinds[kind].hint}
                    </RadioChoice>
                ))}
                <FieldError message={errors.kind} />
            </fieldset>
            <Field
                id="body"
                label="What happened"
                hint="Write a guest's booking reference instead of their name."
                error={errors.body}
            >
                <Textarea
                    id="body"
                    rows={5}
                    maxLength={5000}
                    required
                    aria-invalid={errors.body ? true : undefined}
                    value={data.body}
                    onChange={(event) => setData('body', event.target.value)}
                />
            </Field>
            <Field id="photo" label="Photo (optional)" hint="Only staff can see it." error={errors.photo}>
                <Input
                    // A file field can only be emptied by drawing it again...
                    key={data.photo ? 'chosen' : 'empty'}
                    id="photo"
                    type="file"
                    accept={pictureTypes}
                    aria-invalid={errors.photo ? true : undefined}
                    onChange={(event) => setData('photo', event.target.files?.[0] ?? null)}
                />
            </Field>
            <FieldError message={errors.status} />
            <div>
                <Button type="submit" className="h-12 px-6 text-base" disabled={form.processing || data.kind === ''}>
                    {form.processing ? 'Sending…' : 'Send'}
                </Button>
            </div>
        </form>
    );
}
