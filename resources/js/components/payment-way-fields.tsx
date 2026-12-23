import type { InertiaFormProps } from '@inertiajs/react';
import { useState } from 'react';
import { Field } from '@/components/field';
import { Pair } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { pictureTypes } from '@/lib/pictures';
import type { PaymentWay } from '@/types';

export interface WayData {
    name: string;
    account_name: string;
    account_number: string;
    instructions: string;
    code: File | null;
    removes_code: boolean;
}

export const newWay: WayData = {
    name: '',
    account_name: '',
    account_number: '',
    instructions: '',
    code: null,
    removes_code: false,
};

/** Most companies here use one of these. Any other name can be typed. */
const common = ['GCash', 'Maya', 'BDO', 'BPI'];

export function PaymentWayFields({ form, saved }: { form: InertiaFormProps<WayData>; saved?: PaymentWay }) {
    const { data, setData, errors } = form;
    // A file field can only be emptied by drawing it again...
    const [round, setRound] = useState(0);
    const shown = saved?.code && !data.removes_code ? saved.code : null;
    const bind = (name: 'name' | 'account_name' | 'account_number' | 'instructions') => ({
        id: name,
        value: data[name],
        'aria-invalid': errors[name] ? true : undefined,
        onChange: (event: { target: { value: string } }) => setData(name, event.target.value),
    });

    return (
        <>
            <Field id="name" label="Bank or e-wallet" error={errors.name}>
                <Input {...bind('name')} list="common-ways" required maxLength={60} placeholder="GCash" />
                <datalist id="common-ways">
                    {common.map((name) => (
                        <option key={name} value={name} />
                    ))}
                </datalist>
            </Field>
            <Pair>
                <Field id="account_name" label="Account name" error={errors.account_name}>
                    <Input {...bind('account_name')} maxLength={120} />
                </Field>
                <Field id="account_number" label="Account or mobile number" error={errors.account_number}>
                    <Input {...bind('account_number')} maxLength={60} className="tabular-nums" />
                </Field>
            </Pair>
            {shown && (
                <div className="grid justify-items-start gap-2">
                    <img
                        src={`/pictures/${shown}`}
                        alt="The QR code that guests scan"
                        className="max-h-56 max-w-full rounded-md border bg-white"
                    />
                    <Button
                        type="button"
                        variant="outline"
                        onClick={() => {
                            setData({ ...data, code: null, removes_code: true });
                            setRound(round + 1);
                        }}
                    >
                        Remove this QR code
                    </Button>
                </div>
            )}
            <Field
                id="code"
                label={shown ? 'Use another QR code (optional)' : 'QR code (optional)'}
                hint="Save it from your banking app as a picture. Guests scan it instead of typing the number."
                error={errors.code}
            >
                <Input
                    key={round}
                    id="code"
                    type="file"
                    accept={pictureTypes}
                    aria-invalid={errors.code ? true : undefined}
                    onChange={(event) => setData('code', event.target.files?.[0] ?? null)}
                />
            </Field>
            <Field
                id="instructions"
                label="Note to guests (optional)"
                hint="For example: Write your booking number in the message."
                error={errors.instructions}
            >
                <Textarea {...bind('instructions')} rows={2} maxLength={500} />
            </Field>
        </>
    );
}
