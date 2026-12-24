import { useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { type PackageChoice, PackageSelect } from '@/components/package-select';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { weekdays, zoneName } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { DepartureSchedule } from '@/types';

interface FormData {
    tour_package_id: string;
    weekdays: number[];
    starts_on: string;
    ends_on: string;
    departure_time: string;
    min_pax: string;
    capacity: string;
    decision_days: string;
}

type TextField = Exclude<keyof FormData, 'weekdays'>;

interface Props {
    packages: PackageChoice[];
    today: string;
    schedule?: DepartureSchedule;
}

export function ScheduleForm({ packages, today, schedule }: Props) {
    const form = useForm<FormData>({
        tour_package_id: String(schedule?.tour_package_id ?? ''),
        weekdays: schedule?.weekdays ?? [],
        starts_on: schedule?.starts_on ?? '',
        ends_on: schedule?.ends_on ?? '',
        departure_time: schedule?.departure_time ?? '',
        min_pax: String(schedule?.min_pax ?? ''),
        capacity: String(schedule?.capacity ?? ''),
        decision_days: String(schedule?.decision_days ?? ''),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    const text = (name: TextField) => ({
        id: name,
        value: data[name],
        required: true,
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <form
            className="grid gap-10"
            onSubmit={(event) => {
                event.preventDefault();
                const options = { preserveScroll: true, onError: focusFirstError };

                if (schedule) {
                    form.put(`/schedules/${schedule.id}`, options);
                } else {
                    form.post('/schedules', options);
                }
            }}
        >
            <Section title="Pattern">
                {!schedule && (
                    <PackageSelect
                        packages={packages}
                        value={data.tour_package_id}
                        error={errors.tour_package_id}
                        onChange={(tour) =>
                            setData({
                                ...data,
                                tour_package_id: String(tour.id),
                                departure_time: tour.departure_time ?? data.departure_time,
                                min_pax: String(tour.min_pax),
                                capacity: String(tour.max_pax),
                                decision_days: String(tour.decision_days),
                            })
                        }
                    />
                )}
                <fieldset className="grid gap-2">
                    <legend className="mb-2 text-sm font-medium">Days</legend>
                    <div className="flex flex-wrap gap-x-5">
                        {weekdays.map(({ value, name }) => (
                            <Label key={value} className="min-h-11 gap-2 font-normal">
                                <Checkbox
                                    checked={data.weekdays.includes(value)}
                                    aria-invalid={errors.weekdays ? true : undefined}
                                    onCheckedChange={(checked) =>
                                        setData(
                                            'weekdays',
                                            checked === true
                                                ? [...data.weekdays, value].sort((a, b) => a - b)
                                                : data.weekdays.filter((day) => day !== value),
                                        )
                                    }
                                />
                                {name}
                            </Label>
                        ))}
                    </div>
                    <FieldError message={errors.weekdays} />
                </fieldset>
                <Pair>
                    <Field id="starts_on" label="First date" error={errors.starts_on}>
                        <Input {...text('starts_on')} type="date" min={schedule ? undefined : today} />
                    </Field>
                    <Field
                        id="ends_on"
                        label="Last date"
                        hint="At most one year after the first date."
                        error={errors.ends_on}
                    >
                        <Input {...text('ends_on')} type="date" min={data.starts_on || today} />
                    </Field>
                    <Field
                        id="departure_time"
                        label="Departure time"
                        hint={`${zoneName(packages.find((tour) => String(tour.id) === data.tour_package_id)?.time_zone ?? 'Asia/Manila')}.`}
                        error={errors.departure_time}
                    >
                        <Input {...text('departure_time')} type="time" />
                    </Field>
                </Pair>
            </Section>

            <Section title="Guests">
                <Pair>
                    <Field id="min_pax" label="Minimum guests" error={errors.min_pax}>
                        <Input {...text('min_pax')} type="number" min={1} max={1000} />
                    </Field>
                    <Field
                        id="capacity"
                        label="Capacity"
                        hint="The most guests each departure can take."
                        error={errors.capacity}
                    >
                        <Input {...text('capacity')} type="number" min={1} max={1000} />
                    </Field>
                    <Field
                        id="decision_days"
                        label="Decision days"
                        hint="How many days before a trip you decide whether it runs."
                        error={errors.decision_days}
                    >
                        <Input {...text('decision_days')} type="number" min={0} max={365} />
                    </Field>
                </Pair>
            </Section>

            <SaveBar
                label={schedule ? 'Save changes' : 'Create departures'}
                processing={form.processing}
                error={
                    form.hasErrors
                        ? ((schedule && errors.tour_package_id) ?? 'Not saved. Please fix the fields marked in red.')
                        : null
                }
            />
        </form>
    );
}
