import { Field } from '@/components/field';
import { Input } from '@/components/ui/input';

export interface RideDetailsData {
    pickup_address: string;
    dropoff_address: string;
    flight_number: string;
}

interface Props {
    data: RideDetailsData;
    onChange: (changes: Partial<RideDetailsData>) => void;
    errors: Record<string, string | undefined>;
    /** The van stays with them for some hours, so it may bring them anywhere. */
    byHours?: boolean;
    /** The office can still ask for the address later. */
    isOffice?: boolean;
}

/** Where a van picks its guests up and drops them off, and the flight they come with. */
export function RideDetailsFields({ data, onChange, errors, byHours = false, isOffice = false }: Props) {
    const bind = (name: keyof RideDetailsData) => ({
        id: name,
        className: isOffice ? undefined : 'h-11 text-base',
        autoComplete: 'off',
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => onChange({ [name]: event.target.value }),
    });

    return (
        <div className="grid gap-5">
            <Field
                id="pickup_address"
                label={isOffice ? 'Pick them up at (optional)' : 'Pick us up at'}
                hint="A hotel, an address, or the airport and terminal."
                error={errors.pickup_address}
            >
                <Input {...bind('pickup_address')} required={!isOffice} maxLength={300} />
            </Field>
            <Field
                id="dropoff_address"
                label={`${isOffice ? 'Drop them off at' : 'Drop us off at'}${byHours || isOffice ? ' (optional)' : ''}`}
                error={errors.dropoff_address}
            >
                <Input {...bind('dropoff_address')} required={!byHours && !isOffice} maxLength={300} />
            </Field>
            <Field
                id="flight_number"
                label="Flight number (optional)"
                hint="Such as PR 2787. The driver then knows if your flight is late."
                error={errors.flight_number}
            >
                <Input {...bind('flight_number')} maxLength={20} />
            </Field>
        </div>
    );
}
