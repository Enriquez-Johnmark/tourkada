import { Link, useForm, usePage } from '@inertiajs/react';
import { ConfirmButton } from '@/components/confirm-button';
import { DiscountFields, discountData, discountToSend } from '@/components/discount-fields';
import { Field, FieldError } from '@/components/field';
import { Pair, SaveBar, Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import type { AffiliateCode, SharedProps } from '@/types';

interface Props {
    code: AffiliateCode;
    is_used: boolean;
    /** How many bookings have its discount now. */
    discounted: number;
}

export default function Edit({ code, is_used, discounted }: Props) {
    const page = usePage<SharedProps & { errors: Record<string, string> }>().props;
    const form = useForm({
        ...discountData(code.discount, code.agent ? 'none' : 'percent'),
        starts_on: code.starts_on ?? '',
        ends_on: code.ends_on ?? '',
        max_bookings: String(code.max_bookings ?? ''),
        is_active: code.is_active,
    });
    const { data, setData } = form;
    const errors = form.errors as Record<string, string | undefined>;

    form.transform((data) => ({
        ...discountToSend(data),
        starts_on: data.discount_kind === 'none' ? null : data.starts_on,
        ends_on: data.discount_kind === 'none' ? null : data.ends_on,
        max_bookings: data.discount_kind === 'none' ? null : data.max_bookings || null,
        is_active: data.is_active,
    }));

    return (
        <PortalLayout
            title={code.code}
            actions={
                <>
                    <Button variant="outline" asChild>
                        <Link href="/affiliate-codes">Back to codes</Link>
                    </Button>
                    {!is_used && (
                        <ConfirmButton
                            label="Delete"
                            title={`Delete ${code.code}?`}
                            description="No booking used it, so nothing else changes."
                            href={`/affiliate-codes/${code.id}`}
                            method="delete"
                        />
                    )}
                </>
            }
        >
            <FieldError message={page.errors.status} />
            <p className="max-w-prose text-muted-foreground">
                {code.agent ? `Belongs to ${code.agent.name}.` : 'A promo code of your company.'} Bookings that already
                used it keep the discount they got.
            </p>
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/affiliate-codes/${code.id}`, { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <Section title="Discount">
                    <DiscountFields
                        data={data}
                        onChange={(changes) => setData({ ...data, ...changes })}
                        errors={errors}
                        canBeNone={code.agent !== null}
                    />
                    {data.discount_kind !== 'none' && (
                        <Field
                            id="max_bookings"
                            label="Limit (optional)"
                            hint={`How many bookings can get the discount. ${discounted} ${discounted === 1 ? 'has' : 'have'} it now. A cancelled booking gives its discount back.`}
                            error={errors.max_bookings}
                        >
                            <Input
                                id="max_bookings"
                                type="number"
                                className="sm:max-w-40"
                                min={1}
                                max={100000}
                                aria-invalid={errors.max_bookings ? true : undefined}
                                value={data.max_bookings}
                                onChange={(event) => setData('max_bookings', event.target.value)}
                            />
                        </Field>
                    )}
                    {data.discount_kind !== 'none' && (
                        <Pair>
                            <Field
                                id="starts_on"
                                label="First day (optional)"
                                hint="The day of booking counts, not the day of the trip."
                                error={errors.starts_on}
                            >
                                <Input
                                    id="starts_on"
                                    type="date"
                                    aria-invalid={errors.starts_on ? true : undefined}
                                    value={data.starts_on}
                                    onChange={(event) => setData('starts_on', event.target.value)}
                                />
                            </Field>
                            <Field
                                id="ends_on"
                                label="Last day (optional)"
                                hint={
                                    code.agent ? 'After it, the code still records who sent the customer.' : undefined
                                }
                                error={errors.ends_on}
                            >
                                <Input
                                    id="ends_on"
                                    type="date"
                                    min={data.starts_on || undefined}
                                    aria-invalid={errors.ends_on ? true : undefined}
                                    value={data.ends_on}
                                    onChange={(event) => setData('ends_on', event.target.value)}
                                />
                            </Field>
                        </Pair>
                    )}
                </Section>
                <Section title="Use">
                    <label className="flex min-h-11 items-start gap-3 py-2 text-sm">
                        <Checkbox
                            className="mt-0.5"
                            checked={data.is_active}
                            onCheckedChange={(checked) => setData('is_active', checked === true)}
                        />
                        <span>
                            <span className="block font-medium">This code works</span>
                            <span className="text-muted-foreground">Clear this to refuse it on new bookings.</span>
                        </span>
                    </label>
                </Section>
                <SaveBar
                    label="Save"
                    processing={form.processing}
                    error={form.hasErrors ? 'Check the marked fields.' : null}
                />
            </form>
        </PortalLayout>
    );
}
