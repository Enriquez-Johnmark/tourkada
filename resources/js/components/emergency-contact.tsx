import { Field } from '@/components/field';
import { Pair } from '@/components/form-section';
import { Input } from '@/components/ui/input';

interface Contact {
    emergency_contact_name: string;
    emergency_contact_number: string;
}

interface Props {
    data: Contact;
    onChange: (changes: Partial<Contact>) => void;
    errors: Record<string, string | undefined>;
}

export function EmergencyContact({ data, onChange, errors }: Props) {
    return (
        <Pair>
            <Field
                id="emergency_contact_name"
                label="Emergency contact"
                hint="Someone who isn't on the trip."
                error={errors.emergency_contact_name}
            >
                <Input
                    id="emergency_contact_name"
                    maxLength={150}
                    aria-invalid={errors.emergency_contact_name ? true : undefined}
                    value={data.emergency_contact_name}
                    onChange={(event) => onChange({ emergency_contact_name: event.target.value })}
                />
            </Field>
            <Field
                id="emergency_contact_number"
                label="Emergency number"
                hint="With the country code."
                error={errors.emergency_contact_number}
            >
                <Input
                    id="emergency_contact_number"
                    type="tel"
                    maxLength={40}
                    aria-invalid={errors.emergency_contact_number ? true : undefined}
                    value={data.emergency_contact_number}
                    onChange={(event) => onChange({ emergency_contact_number: event.target.value })}
                />
            </Field>
        </Pair>
    );
}
