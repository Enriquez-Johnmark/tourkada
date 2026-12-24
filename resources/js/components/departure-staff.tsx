import { useForm } from '@inertiajs/react';
import { ChangeButtons, ChangeRow, Empty } from '@/components/change-list';
import { CheckChoice, ChoiceList } from '@/components/choice';
import { OtherTrips, type OtherTrip } from '@/components/other-trips';
import { roleNames } from '@/lib/format';
import type { Role } from '@/types';

export interface StaffChoice {
    id: number;
    name: string;
    role: Role;
    is_assigned: boolean;
    is_suspended: boolean;
    other_trips: OtherTrip[];
}

export function DepartureStaff({ id, staff, canChange }: { id: number; staff: StaffChoice[]; canChange: boolean }) {
    const assigned = staff.filter((person) => person.is_assigned);

    return (
        <ChangeRow
            title="Staff"
            action={canChange ? (assigned.length > 0 ? 'Change' : 'Choose') : null}
            value={assigned.map(({ name }) => name).join(', ') || <Empty>Nobody yet</Empty>}
        >
            {(close) => <StaffForm id={id} staff={staff} onClose={close} />}
        </ChangeRow>
    );
}

function StaffForm({ id, staff, onClose }: { id: number; staff: StaffChoice[]; onClose: () => void }) {
    const form = useForm({
        user_ids: staff.filter((person) => person.is_assigned && !person.is_suspended).map((person) => person.id),
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/staff`, { preserveScroll: true, onSuccess: onClose });
            }}
        >
            <ChoiceList title="Who runs this departure?" error={errors.user_ids}>
                {staff.map((person) => {
                    const isChosen = data.user_ids.includes(person.id);

                    return (
                        <div key={person.id} className="grid gap-1">
                            <CheckChoice
                                title={person.name}
                                detail={roleNames[person.role]}
                                checked={isChosen}
                                disabled={person.is_suspended}
                                onChange={(checked) =>
                                    setData(
                                        'user_ids',
                                        checked
                                            ? [...data.user_ids, person.id]
                                            : data.user_ids.filter((chosen) => chosen !== person.id),
                                    )
                                }
                            >
                                {person.is_suspended && 'Suspended after being chosen. Save to remove them.'}
                            </CheckChoice>
                            {isChosen && <OtherTrips trips={person.other_trips} start="Also runs" />}
                        </div>
                    );
                })}
            </ChoiceList>
            <ChangeButtons label="Save staff" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
