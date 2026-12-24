import { Link, useForm } from '@inertiajs/react';
import { Plus, X } from 'lucide-react';
import { FieldError } from '@/components/field';
import { Section } from '@/components/form-section';
import { MoneyInput } from '@/components/money-input';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { formatDay, formatPesos, plural } from '@/lib/format';
import { focusFirstError } from '@/lib/forms';
import type { Money } from '@/types';

type Per = 'trip' | 'guest';

interface Cost {
    name: string;
    centavos: number | null;
    per: Per;
}

interface Props {
    departure: { id: number; title: string; departs_on: string };
    costs: Cost[];
    /** The list of the last trip of this package, while this one has none. */
    latest: { departs_on: string; costs: Cost[] } | null;
    money: Money;
}

let nextKey = 0;
const withKey = (cost: Cost) => ({ ...cost, key: `cost-${nextKey++}` });

export default function Costs({ departure, costs, latest, money }: Props) {
    const form = useForm({ costs: costs.map(withKey) });
    const errors = form.errors as Record<string, string | undefined>;
    const items = form.data.costs;
    const path = `/departures/${departure.id}`;
    const setItems = (items: typeof form.data.costs) => form.setData('costs', items);
    const change = (key: string, changes: Partial<Cost>) =>
        setItems(items.map((item) => (item.key === key ? { ...item, ...changes } : item)));
    // Follows what is typed, so nobody has to save first to see it...
    const total = items.reduce(
        (sum, { centavos, per }) => sum + (centavos ?? 0) * (per === 'guest' ? money.guests : 1),
        0,
    );
    const profit = money.owed_centavos - money.fees_centavos - total;

    return (
        <PortalLayout
            title="Costs and profit"
            actions={
                <Button variant="outline" asChild>
                    <Link href={`${path}/edit`}>Back to departure</Link>
                </Button>
            }
        >
            <div>
                <p className="font-semibold">{departure.title}</p>
                <p className="text-sm text-muted-foreground">{formatDay(departure.departs_on)}</p>
            </div>
            <dl
                aria-live="polite"
                className="grid max-w-xl gap-x-6 gap-y-2 rounded-lg border bg-card p-4 text-sm [&_dd]:text-right [&_dd]:tabular-nums"
            >
                <div className="flex justify-between gap-4">
                    <dt>
                        What guests owe
                        <span className="block text-muted-foreground">
                            {plural(money.guests, 'confirmed guest')}, and fees for cancelling
                        </span>
                    </dt>
                    <dd>{formatPesos(money.owed_centavos)}</dd>
                </div>
                {money.fees_centavos > 0 && (
                    <div className="flex justify-between gap-4">
                        <dt>Government and port fees in the price</dt>
                        <dd>{formatPesos(money.fees_centavos)}</dd>
                    </div>
                )}
                <div className="flex justify-between gap-4">
                    <dt>Costs</dt>
                    <dd>{formatPesos(total)}</dd>
                </div>
                <div className="flex justify-between gap-4 border-t pt-2 text-base font-semibold">
                    <dt>{profit < 0 ? 'Loss' : 'Profit'}</dt>
                    <dd>{formatPesos(Math.abs(profit))}</dd>
                </div>
            </dl>
            <form
                className="grid gap-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.transform(({ costs }) => ({
                        costs: costs.map(({ name, centavos, per }) => ({ name, centavos, per })),
                    }));
                    form.put(`${path}/costs`, { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Costs">
                    <p className="text-sm text-muted-foreground">
                        Such as the boat, food, entrance fees and what the guide gets.
                    </p>
                    {items.length === 0 && latest && (
                        <div className="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-card px-4 py-3">
                            <p className="text-sm">
                                The trip on {formatDay(latest.departs_on)} has {plural(latest.costs.length, 'cost')}.
                            </p>
                            <Button type="button" variant="outline" onClick={() => setItems(latest.costs.map(withKey))}>
                                Use the same costs
                            </Button>
                        </div>
                    )}
                    {items.map(({ key, name, centavos, per }, index) => {
                        const error = (field: string) => errors[`costs.${index}.${field}`];

                        return (
                            <div key={key} className="grid gap-1">
                                <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_auto]">
                                    <div className="col-span-2 grid gap-2 sm:col-span-1">
                                        <Label htmlFor={`${key}-name`}>What it is</Label>
                                        <Input
                                            id={`${key}-name`}
                                            required
                                            maxLength={60}
                                            aria-invalid={error('name') ? true : undefined}
                                            value={name}
                                            onChange={(event) => change(key, { name: event.target.value })}
                                        />
                                    </div>
                                    <div className="col-span-2 grid gap-2 sm:col-span-1">
                                        <Label htmlFor={`${key}-amount`}>Amount</Label>
                                        <MoneyInput
                                            id={`${key}-amount`}
                                            required
                                            aria-invalid={error('centavos') ? true : undefined}
                                            centavos={centavos}
                                            onCentavosChange={(centavos) => change(key, { centavos })}
                                        />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor={`${key}-per`}>For</Label>
                                        <Select value={per} onValueChange={(per) => change(key, { per: per as Per })}>
                                            <SelectTrigger id={`${key}-per`} className="w-full">
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="trip">The whole trip</SelectItem>
                                                <SelectItem value="guest">Each guest</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Remove ${name || `cost ${index + 1}`}`}
                                        onClick={() => setItems(items.filter((item) => item.key !== key))}
                                    >
                                        <X />
                                    </Button>
                                </div>
                                <FieldError message={error('name') ?? error('centavos') ?? error('per')} />
                            </div>
                        );
                    })}
                    <FieldError message={errors.costs} />
                    <div>
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => setItems([...items, withKey({ name: '', centavos: null, per: 'trip' })])}
                        >
                            <Plus />
                            Add a cost
                        </Button>
                    </div>
                </Section>
                <div>
                    <Button type="submit" disabled={form.processing}>
                        {form.processing ? 'Saving…' : 'Save costs'}
                    </Button>
                </div>
            </form>
        </PortalLayout>
    );
}
