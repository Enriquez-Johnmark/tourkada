import { Link, useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { PortalLayout } from '@/layouts/portal-layout';

export default function Create({ agents }: { agents: { id: number; name: string }[] }) {
    const form = useForm({ agent_id: '', code: '' });

    return (
        <PortalLayout
            title="New code"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/affiliate-codes">Back to codes</Link>
                </Button>
            }
        >
            {agents.length === 0 ? (
                <p className="max-w-prose text-muted-foreground">
                    A code belongs to an agent, and there are none yet. An Admin invites them on the Staff page.
                </p>
            ) : (
                <form
                    className="grid max-w-md gap-5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/affiliate-codes');
                    }}
                >
                    <Field id="agent_id" label="Agent" error={form.errors.agent_id}>
                        <Select value={form.data.agent_id} onValueChange={(id) => form.setData('agent_id', id)}>
                            <SelectTrigger
                                id="agent_id"
                                className="w-full"
                                aria-invalid={form.errors.agent_id ? true : undefined}
                            >
                                <SelectValue placeholder="Choose an agent" />
                            </SelectTrigger>
                            <SelectContent>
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
                        hint="3 to 20 letters and numbers, such as PILAR10. It can't change later."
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
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Create code
                        </Button>
                    </div>
                </form>
            )}
        </PortalLayout>
    );
}
