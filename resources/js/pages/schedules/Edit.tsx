import { ConfirmButton } from '@/components/confirm-button';
import type { PackageChoice } from '@/components/package-select';
import { ScheduleForm } from '@/components/schedule-form';
import { PortalLayout } from '@/layouts/portal-layout';
import type { DepartureSchedule } from '@/types';

interface Props {
    schedule: DepartureSchedule;
    packages: PackageChoice[];
    today: string;
}

export default function Edit({ schedule, packages, today }: Props) {
    const { title } = schedule.tour_package;

    return (
        <PortalLayout
            isForm
            title={title}
            back={{ href: '/schedules', label: 'schedules' }}
            actions={
                <ConfirmButton
                    label="Delete schedule"
                    title={`Delete the schedule for ${title}?`}
                    description="Upcoming departures that nobody has confirmed are deleted too. Confirmed, past and cancelled ones stay."
                    href={`/schedules/${schedule.id}`}
                    method="delete"
                />
            }
        >
            <p className="max-w-prose text-muted-foreground">
                Saving updates the upcoming departures of this schedule, including any you edited one by one. Confirmed,
                past and cancelled departures stay as they are.
            </p>
            <ScheduleForm packages={packages} today={today} schedule={schedule} />
        </PortalLayout>
    );
}
