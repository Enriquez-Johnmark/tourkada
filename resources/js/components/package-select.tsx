import { Field } from '@/components/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { PackageStatus } from '@/types';

export interface PackageChoice {
    id: number;
    title: string;
    status: PackageStatus;
    departure_time: string | null;
    time_zone: string;
    min_pax: number;
    max_pax: number;
    decision_days: number;
    base_price_centavos: number;
}

interface Props {
    packages: PackageChoice[];
    value: string;
    error?: string;
    onChange: (tour: PackageChoice) => void;
}

export function PackageSelect({ packages, value, error, onChange }: Props) {
    return (
        <Field id="tour_package_id" label="Package" error={error}>
            <Select
                value={value}
                onValueChange={(id) => {
                    const tour = packages.find((choice) => String(choice.id) === id);

                    if (tour) {
                        onChange(tour);
                    }
                }}
            >
                <SelectTrigger id="tour_package_id" className="w-full" aria-invalid={error ? true : undefined}>
                    <SelectValue placeholder="Choose a package" />
                </SelectTrigger>
                <SelectContent>
                    {packages.map((tour) => (
                        <SelectItem key={tour.id} value={String(tour.id)}>
                            {tour.title}
                            {tour.status !== 'published' && ` (${tour.status})`}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </Field>
    );
}
