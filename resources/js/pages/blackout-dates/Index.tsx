import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmButton } from '@/components/confirm-button';
import { DepartureStatusBadge } from '@/components/departure-status';
import { Field } from '@/components/field';
import { Pair, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatDays, formatTime } from '@/lib/format';
import type { BlackoutDate, Departure } from '@/types';

interface Props {
    blackouts: { blackout: BlackoutDate; departures: Departure[] }[];
    today: string;
}

export default function Index({ blackouts, today }: Props) {
    const [firstDay, setFirstDay] = useState('');

    return (
        <PortalLayout isForm title="Blackout dates" back={{ href: '/departures', label: 'departures' }}>
            <p className="max-w-prose text-muted-foreground">
                Days when nothing runs. Schedules skip them, and nobody can plan a departure on them.
            </p>

            {blackouts.length > 0 && (
                <ul className="grid divide-y rounded-lg border bg-card">
                    {blackouts.map(({ blackout, departures }) => (
                        <li key={blackout.id} className="grid gap-3 p-4">
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <div>
                                    <p className="font-medium">{blackout.reason}</p>
                                    <p className="text-sm text-muted-foreground">
                                        {formatDays(blackout.starts_on, blackout.ends_on)}
                                    </p>
                                </div>
                                <ConfirmButton
                                    label="Remove"
                                    title={`Remove ${blackout.reason}?`}
                                    description="Your schedules create the departures they skipped on these days."
                                    href={`/blackout-dates/${blackout.id}`}
                                    method="delete"
                                />
                            </div>
                            {departures.length > 0 && (
                                <div className="grid gap-2 rounded-md border px-3 py-2 text-sm">
                                    <p className="font-medium">
                                        {departures.length === 1
                                            ? 'One departure is still on these days. Cancel it if it won’t run.'
                                            : `${departures.length} departures are still on these days. Cancel those that won’t run.`}
                                    </p>
                                    <ul className="grid gap-1">
                                        {departures.map((departure) => (
                                            <li key={departure.id} className="flex flex-wrap items-center gap-x-2">
                                                <Link
                                                    href={`/departures/${departure.id}/edit`}
                                                    className="py-1 underline underline-offset-4"
                                                >
                                                    {departure.tour_package.title}, {formatDay(departure.departs_on)},{' '}
                                                    {formatTime(departure.departure_time, departure.time_zone)}
                                                </Link>
                                                <DepartureStatusBadge status={departure.status} />
                                            </li>
                                        ))}
                                    </ul>
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            )}

            <Form action="/blackout-dates" method="post" resetOnSuccess options={{ preserveScroll: true }}>
                {({ errors, processing }) => (
                    <Section title="Add dates">
                        <Field
                            id="reason"
                            label="Reason"
                            hint="Such as Holy Week or boat repairs."
                            error={errors.reason}
                        >
                            <Input
                                id="reason"
                                name="reason"
                                maxLength={150}
                                required
                                aria-invalid={errors.reason ? true : undefined}
                            />
                        </Field>
                        <Pair>
                            <Field id="starts_on" label="First day" error={errors.starts_on}>
                                <Input
                                    id="starts_on"
                                    name="starts_on"
                                    type="date"
                                    min={today}
                                    required
                                    aria-invalid={errors.starts_on ? true : undefined}
                                    onChange={(event) => setFirstDay(event.target.value)}
                                />
                            </Field>
                            <Field
                                id="ends_on"
                                label="Last day"
                                hint="For one day, use the same date."
                                error={errors.ends_on}
                            >
                                <Input
                                    id="ends_on"
                                    name="ends_on"
                                    type="date"
                                    min={firstDay || today}
                                    required
                                    aria-invalid={errors.ends_on ? true : undefined}
                                />
                            </Field>
                        </Pair>
                        <div>
                            <Button type="submit" disabled={processing}>
                                Add blackout dates
                            </Button>
                        </div>
                    </Section>
                )}
            </Form>
        </PortalLayout>
    );
}
