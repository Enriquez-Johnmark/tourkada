import type { ReactNode } from 'react';
import { FieldError } from '@/components/field';
import { Checkbox } from '@/components/ui/checkbox';

interface ListProps {
    /** The question that these choices answer. */
    title: string;
    hint?: ReactNode;
    error?: string;
    children: ReactNode;
}

/** Choices that answer one question. */
export function ChoiceList({ title, hint, error, children }: ListProps) {
    return (
        <fieldset className="grid min-w-0 gap-2">
            <legend className="mb-2 text-sm font-medium">{title}</legend>
            {hint && <p className="-mt-2 mb-1 max-w-prose text-sm text-muted-foreground">{hint}</p>}
            {children}
            <FieldError message={error} />
        </fieldset>
    );
}

interface Props {
    checked: boolean;
    disabled?: boolean;
    onChange: (isChecked: boolean) => void;
    title: string;
    /** A few words beside the title, such as someone's role. */
    detail?: string;
    /** What it means, below the title. */
    children?: ReactNode;
}

const row =
    'flex min-h-11 cursor-pointer items-start gap-3 rounded-md border px-3 py-2.5 transition-colors hover:bg-accent has-focus-visible:border-ring has-disabled:cursor-default has-disabled:hover:bg-transparent';

/** Something to tick. The whole row can be pressed. */
export function CheckChoice({ checked, disabled, onChange, title, detail, children }: Props) {
    return (
        <label className={`${row} has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-secondary`}>
            <Checkbox
                className="mt-0.5"
                checked={checked}
                disabled={disabled}
                onCheckedChange={(state) => onChange(state === true)}
            />
            <ChoiceText title={title} detail={detail}>
                {children}
            </ChoiceText>
        </label>
    );
}

/** Something short to tick, beside others like it. */
export function CheckChip({ checked, onChange, title }: Pick<Props, 'checked' | 'onChange' | 'title'>) {
    return (
        <label className="flex min-h-11 cursor-pointer items-center gap-2 rounded-md border px-3 text-sm transition-colors hover:bg-accent has-focus-visible:border-ring has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-secondary md:min-h-10">
            <Checkbox checked={checked} onCheckedChange={(state) => onChange(state === true)} />
            {title}
        </label>
    );
}

interface RadioProps extends Omit<Props, 'onChange'> {
    /** Choices with the same name belong together. */
    name: string;
    onSelect: () => void;
}

/** One of several. The whole row can be pressed. */
export function RadioChoice({ name, checked, disabled, onSelect, title, detail, children }: RadioProps) {
    return (
        <label className={`${row} has-checked:border-primary has-checked:bg-secondary`}>
            <input
                type="radio"
                name={name}
                className="mt-0.5 size-5 shrink-0 accent-primary"
                checked={checked}
                disabled={disabled}
                onChange={onSelect}
            />
            <ChoiceText title={title} detail={detail}>
                {children}
            </ChoiceText>
        </label>
    );
}

function ChoiceText({ title, detail, children }: Pick<Props, 'title' | 'detail' | 'children'>) {
    return (
        <span className="grid min-w-0 gap-0.5 text-sm leading-6">
            <span>
                <span className="font-medium">{title}</span>
                {detail && <span className="text-muted-foreground"> {detail}</span>}
            </span>
            {children && <span className="leading-5 text-muted-foreground">{children}</span>}
        </span>
    );
}
