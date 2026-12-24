import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';

const OURS = 'ours';

export default function Create({ agents }: { agents: { id: number; name: string }[] }) {
    const form = useForm<{ agent_id: string | null; code: string }>({ agent_id: null, code: '' });

    return (
        <PortalLayout isForm title="New code" back={{ href: '/affiliate-codes', label: 'codes' }}>
            <form
                className="grid gap-5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/affiliate-codes', { onError: focusFirstError });
                }}
            >
                <Section title="The code" hint="Next, you choose what it takes off the price.">
                    <Field
                        id="agent_id"
                        label="Whose code is it?"
                        hint="An agent's code also counts who they sent. An Admin invites agents on the Staff page."
                        error={form.errors.agent_id}
                    >
                        <Select
                            value={form.data.agent_id ?? OURS}
                            onValueChange={(id) => form.setData('agent_id', id === OURS ? null : id)}
                        >
                            <SelectTrigger
                                id="agent_id"
                                className="w-full"
                                aria-invalid={form.errors.agent_id ? true : undefined}
                            >
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value={OURS}>Your company, for a promotion</SelectItem>
                                {agents.map((agent) => (
                                    <SelectItem key={agent.id} value={String(agent.id)}>
                                        {agent.name}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </Field>
                    <Field
                        id="code"
                        label="Code"
                        hint="3 to 20 letters and numbers, such as SUMMER10. It can't change later."
                        error={form.errors.code}
                    >
                        <Input
                            id="code"
                            required
                            minLength={3}
                            maxLength={20}
                            autoCapitalize="characters"
                            autoComplete="off"
                            className="uppercase"
                            aria-invalid={form.errors.code ? true : undefined}
                            value={form.data.code}
                            onChange={(event) => form.setData('code', event.target.value)}
                        />
                    </Field>
                </Section>
                <SaveBar label="Create code" processing={form.processing} isDirty={form.isDirty} />
            </form>
        </PortalLayout>
    );
}
