import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

interface Props {
    packages: { id: number; title: string }[];
    value: number | null;
    onChange: (id: string | null) => void;
}

const everything = 'all';

export function PackageFilter({ packages, value, onChange }: Props) {
    return (
        <div className="flex min-w-0 items-center gap-2">
            <Label htmlFor="package">Package</Label>
            <Select
                value={value === null ? everything : String(value)}
                onValueChange={(chosen) => onChange(chosen === everything ? null : chosen)}
            >
                <SelectTrigger id="package" className="w-56 min-w-0 shrink">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectItem value={everything}>All packages</SelectItem>
                    {packages.map((tour) => (
                        <SelectItem key={tour.id} value={String(tour.id)}>
                            {tour.title}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </div>
    );
}
