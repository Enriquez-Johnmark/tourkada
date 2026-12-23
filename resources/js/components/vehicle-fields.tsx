import { Field } from '@/components/field';
import { Pair } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { VehicleKind } from '@/types';

export interface VehicleData {
    name: string;
    kind: VehicleKind;
    seats: string;
}

export const kindNames: Record<VehicleKind, string> = { road: 'Van, bus or car', boat: 'Boat' };

interface Props {
    data: VehicleData;
    onChange: (changes: Partial<VehicleData>) => void;
    errors: Partial<Record<keyof VehicleData, string>>;
}

export function VehicleFields({ data, onChange, errors }: Props) {
    return (
        <>
            <Field
                id="name"
                label="Name"
                hint="What your team calls it, such as White van or MB Amihan."
                error={errors.name}
            >
                <Input
                    id="name"
                    required
                    maxLength={100}
                    autoComplete="off"
                    aria-invalid={errors.name ? true : undefined}
                    value={data.name}
                    onChange={(event) => onChange({ name: event.target.value })}
                />
            </Field>
            <Pair>
                <Field id="kind" label="Kind" error={errors.kind}>
                    <Select value={data.kind} onValueChange={(kind) => onChange({ kind: kind as VehicleKind })}>
                        <SelectTrigger id="kind" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {Object.entries(kindNames).map(([kind, name]) => (
                                <SelectItem key={kind} value={kind}>
                                    {name}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field
                    id="seats"
                    label="Seats for guests"
                    hint="Leave out the driver, the crew and the guide."
                    error={errors.seats}
                >
                    <Input
                        id="seats"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={1000}
                        required
                        aria-invalid={errors.seats ? true : undefined}
                        value={data.seats}
                        onChange={(event) => onChange({ seats: event.target.value })}
                    />
                </Field>
            </Pair>
        </>
    );
}
