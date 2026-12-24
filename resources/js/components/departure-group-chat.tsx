import { useForm } from '@inertiajs/react';
import { ChangeButtons, ChangeRow, Empty } from '@/components/change-list';
import { Field, FieldError } from '@/components/field';
import { Input } from '@/components/ui/input';

interface Props {
    /** Of the departure. */
    id: number;
    link: string | null;
}

/** The WhatsApp or other group of one date, saved on its own. */
export function DepartureGroupChat({ id, link, canChange }: Props & { canChange: boolean }) {
    return (
        <ChangeRow
            title="Group chat"
            action={canChange ? (link ? 'Change' : 'Add') : null}
            value={link ? <span className="break-all">{link}</span> : <Empty>No link yet</Empty>}
        >
            {(close) => <LinkForm id={id} link={link} onClose={close} />}
        </ChangeRow>
    );
}

function LinkForm({ id, link, onClose }: Props & { onClose: () => void }) {
    const form = useForm({ group_chat_url: link ?? '' });
    const { group_chat_url: error, status } = form.errors as Record<string, string | undefined>;

    return (
        <form
            className="grid gap-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/departures/${id}/group-chat`, { preserveScroll: true, onSuccess: onClose });
            }}
        >
            <Field
                id="group_chat_url"
                label="Link to join"
                hint="From WhatsApp, Messenger or another app. Only guests with a confirmed booking get it, in their confirmation and reminder and with their booking on your site."
                error={error}
            >
                <Input
                    id="group_chat_url"
                    type="url"
                    maxLength={500}
                    placeholder="https://chat.whatsapp.com/…"
                    aria-invalid={error ? true : undefined}
                    value={form.data.group_chat_url}
                    onChange={(event) => form.setData('group_chat_url', event.target.value)}
                />
            </Field>
            <FieldError message={status} />
            <ChangeButtons label="Save link" processing={form.processing} onCancel={onClose} />
        </form>
    );
}
