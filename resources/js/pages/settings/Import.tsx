import { Link, useForm } from '@inertiajs/react';
import { useId, useRef } from 'react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PortalLayout } from '@/layouts/portal-layout';
import { plural } from '@/lib/format';

type Kind = 'packages' | 'departures' | 'bookings';
type DateOrder = 'year_first' | 'day_first' | 'month_first';

interface Column {
    name: string;
    is_required: boolean;
    about: string;
    example: string;
}

interface Props {
    files: { kind: Kind; columns: Column[]; example: string }[];
    most_lines: number;
}

const about: Record<Kind, { title: string; text: string }> = {
    packages: {
        title: '1. Packages',
        text: 'Each becomes a draft. Add its itinerary and photos, then publish it.',
    },
    departures: {
        title: '2. Departures',
        text: "Only dates still to come. Each becomes a draft, so your site can't sell a seat that a booking in your next file already has.",
    },
    bookings: {
        title: '3. Bookings',
        text: 'One line for each guest. Their seats are confirmed, and a departure in this file goes on sale with its booked seats already taken. Nobody gets an email about it now. The usual reminders before a trip do go out.',
    },
};

const dateOrders: Record<DateOrder, string> = {
    year_first: '2027-01-31',
    day_first: '31/01/2027',
    month_first: '01/31/2027',
};

/** Where a new company reads in what it has in spreadsheets. */
export default function Import({ files, most_lines }: Props) {
    return (
        <PortalLayout
            title="Bring your data along"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                Read in what you have in Excel or another spreadsheet, in this order. Save each file as{' '}
                <span className="whitespace-nowrap">CSV UTF-8</span>, with at most {most_lines} lines. If one line has a
                mistake, nothing in the file is saved.
            </p>
            <div className="grid gap-12">
                {files.map((file) => (
                    <FileForm key={file.kind} {...file} />
                ))}
            </div>
        </PortalLayout>
    );
}

function FileForm({ kind, columns, example }: Props['files'][number]) {
    const id = useId();
    const chosen = useRef<HTMLInputElement>(null);
    const form = useForm<{ kind: Kind; dates: DateOrder; file: File | null }>({
        kind,
        dates: 'year_first',
        file: null,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const mistakes = Object.entries(errors)
        .filter(([key]) => key.startsWith('lines.'))
        .map(([key, message]) => ({ line: Number(key.slice(6)), message }))
        .sort((one, other) => one.line - other.line);

    return (
        <section aria-labelledby={`${id}-title`} className="grid gap-5 border-t pt-6">
            <div className="grid gap-2">
                <h2 id={`${id}-title`} className="text-lg font-semibold">
                    {about[kind].title}
                </h2>
                <p className="max-w-prose text-muted-foreground">{about[kind].text}</p>
            </div>
            <details className="group">
                <summary className="flex min-h-11 w-fit cursor-pointer items-center rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50">
                    The columns of this file
                </summary>
                <div className="mt-2 rounded-lg border bg-card">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Column</TableHead>
                                <TableHead>What to write</TableHead>
                                <TableHead>Example</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {columns.map((column) => (
                                <TableRow key={column.name}>
                                    <TableCell className="font-medium">{column.name}</TableCell>
                                    <TableCell className="whitespace-normal">
                                        {column.is_required ? column.about : `Optional. ${column.about}`}
                                    </TableCell>
                                    <TableCell className="whitespace-normal">{column.example}</TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            </details>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/settings/import', {
                        preserveScroll: true,
                        onSuccess: () => {
                            form.reset('file');

                            if (chosen.current) {
                                chosen.current.value = '';
                            }
                        },
                    });
                }}
            >
                <div className="flex flex-wrap items-start gap-5">
                    <Field id={`${id}-file`} label={`File with ${kind}`} error={errors.file}>
                        <Input
                            ref={chosen}
                            id={`${id}-file`}
                            type="file"
                            accept=".csv,text/csv"
                            required
                            className="max-w-sm"
                            aria-invalid={errors.file ? true : undefined}
                            onChange={(event) => {
                                form.clearErrors();
                                form.setData('file', event.target.files?.[0] ?? null);
                            }}
                        />
                    </Field>
                    {kind !== 'packages' && (
                        <Field id={`${id}-dates`} label="How it writes 31 January" error={errors.dates}>
                            <Select
                                value={form.data.dates}
                                onValueChange={(dates) => form.setData('dates', dates as DateOrder)}
                            >
                                <SelectTrigger id={`${id}-dates`} className="w-44">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {Object.entries(dateOrders).map(([order, example]) => (
                                        <SelectItem key={order} value={order}>
                                            {example}
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </Field>
                    )}
                </div>
                {mistakes.length > 0 && (
                    <div role="alert" className="grid gap-3 rounded-lg border border-destructive/40 bg-card p-4">
                        <p className="font-medium text-destructive">
                            Nothing was saved. Fix {plural(mistakes.length, 'line')} and send the file again.
                        </p>
                        <ul className="grid gap-2 text-sm">
                            {mistakes.map(({ line, message }) => (
                                <li key={line} className="grid gap-x-4 sm:grid-cols-[5rem_1fr]">
                                    <span className="font-medium">Line {line}</span>
                                    <span className="break-words">{message}</span>
                                </li>
                            ))}
                        </ul>
                    </div>
                )}
                <div className="flex flex-wrap items-center gap-3">
                    <Button type="submit" disabled={form.processing || !form.data.file}>
                        {form.processing ? 'Reading…' : `Read in ${kind}`}
                    </Button>
                    <Button variant="outline" asChild>
                        <a href={`data:text/csv;charset=utf-8,${encodeURIComponent(example)}`} download={`${kind}.csv`}>
                            Get an example file
                        </a>
                    </Button>
                </div>
            </form>
        </section>
    );
}
