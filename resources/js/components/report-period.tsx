import { Link, useForm } from '@inertiajs/react';
import { FilterTabs } from '@/components/filter-tabs';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

interface Days {
    from: string;
    to: string;
}

/** The reports, which keep the days when someone goes from one to the other. */
export function ReportTabs({ current, from, to }: Days & { current: string }) {
    return (
        <FilterTabs
            label="Reports"
            current={current}
            options={[
                { value: '/reports', label: 'Trips' },
                { value: '/reports/money', label: 'Money' },
            ]}
            href={(path) => `${path}?from=${from}&to=${to}`}
        />
    );
}

interface PeriodProps extends Days {
    path: string;
    /** Says which day of a trip or a payment counts. */
    label: string;
    today: string;
    /** What else the page shows, which stays when the days change. */
    kept?: Record<string, string>;
}

/** The days that a report is about. */
export function ReportPeriod({ path, label, from, to, today, kept = {} }: PeriodProps) {
    const form = useForm({ from, to });
    form.transform((days) => ({ ...kept, ...days }));
    const address = (days: Record<string, string>) => {
        const query = new URLSearchParams({ ...kept, ...days }).toString();

        return query ? `${path}?${query}` : path;
    };
    const year = today.slice(0, 4);

    return (
        <form
            className="flex flex-wrap items-end gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                form.get(path);
            }}
        >
            <div className="grid gap-2">
                <Label htmlFor="from">{label}</Label>
                <Input
                    id="from"
                    type="date"
                    required
                    value={form.data.from}
                    onChange={(event) => form.setData('from', event.target.value)}
                />
            </div>
            <div className="grid gap-2">
                <Label htmlFor="to">Until</Label>
                <Input
                    id="to"
                    type="date"
                    required
                    value={form.data.to}
                    onChange={(event) => form.setData('to', event.target.value)}
                />
            </div>
            <Button type="submit" variant="outline">
                Show
            </Button>
            <Button variant="ghost" asChild>
                <Link href={address({})}>This month</Link>
            </Button>
            <Button variant="ghost" asChild>
                <Link href={address({ from: `${year}-01-01`, to: `${year}-12-31` })}>This year</Link>
            </Button>
        </form>
    );
}
