import { Link } from '@inertiajs/react';
import { type CSSProperties, useState } from 'react';
import { Field } from '@/components/field';
import { Section } from '@/components/form-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { PortalLayout } from '@/layouts/portal-layout';

interface Props {
    /** The company's booking site. */
    url: string;
    packages: { title: string; url: string }[];
    color: string | null;
}

/** Each other website has styles of its own, so the button brings everything it needs. */
const look = (color: string | null) => ({
    display: 'inline-block',
    padding: '14px 28px',
    'border-radius': '999px',
    background: color ?? '#0f5c63',
    color: '#ffffff',
    font: '600 16px/1.2 system-ui, sans-serif',
    'text-decoration': 'none',
});

const escape = (text: string) =>
    text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');

export default function BookingButton({ url, packages, color }: Props) {
    const [target, setTarget] = useState(url);
    const [text, setText] = useState('Book a trip');
    const [copied, setCopied] = useState<boolean | null>(null);
    const styles = look(color);
    const code = `<a href="${escape(target)}" style="${Object.entries(styles)
        .map(([name, value]) => `${name}: ${value}`)
        .join('; ')}">${escape(text.trim())}</a>`;

    return (
        <PortalLayout
            title="Booking button"
            actions={
                <Button variant="outline" asChild>
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <p className="max-w-prose">
                Do you have a website of your own? Put this button on it, and visitors book on your page here.
            </p>
            <div className="grid gap-10">
                <Section title="The button">
                    <Field id="target" label="What it opens">
                        <Select
                            value={target}
                            onValueChange={(target) => {
                                setTarget(target);
                                setCopied(null);
                            }}
                        >
                            <SelectTrigger id="target" className="w-full sm:max-w-md">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value={url}>All your trips</SelectItem>
                                {packages.map((tour) => (
                                    <SelectItem key={tour.url} value={tour.url}>
                                        {tour.title}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </Field>
                    <Field id="text" label="Words on it">
                        <Input
                            id="text"
                            maxLength={60}
                            className="sm:max-w-md"
                            value={text}
                            onChange={(event) => {
                                setText(event.target.value);
                                setCopied(null);
                            }}
                        />
                    </Field>
                    <div className="grid gap-2">
                        <p className="text-sm font-medium">How it looks</p>
                        <div className="rounded-lg border bg-white p-6">
                            <a
                                href={target}
                                target="_blank"
                                rel="noreferrer"
                                style={
                                    Object.fromEntries(
                                        Object.entries(styles).map(([name, value]) => [
                                            name.replace(/-(\w)/g, (_, letter: string) => letter.toUpperCase()),
                                            value,
                                        ]),
                                    ) as CSSProperties
                                }
                            >
                                {text.trim() || 'Book a trip'}
                            </a>
                        </div>
                    </div>
                </Section>
                <Section title="The code">
                    <Field
                        id="code"
                        label="Paste this into your website"
                        hint="In WordPress, add a Custom HTML block. In Wix or Squarespace, add an Embed or Code block. You can also use only the address with a button that your website makes."
                    >
                        <Textarea id="code" readOnly rows={5} className="font-mono text-sm" value={code} />
                    </Field>
                    <div className="flex flex-wrap items-center gap-3">
                        <Button
                            type="button"
                            disabled={text.trim() === ''}
                            onClick={() => {
                                void navigator.clipboard.writeText(code).then(
                                    () => setCopied(true),
                                    () => setCopied(false),
                                );
                            }}
                        >
                            Copy the code
                        </Button>
                        <p role="status" className="text-sm">
                            {copied === true && 'Copied.'}
                            {copied === false && 'Your browser refused. Select the code and copy it yourself.'}
                        </p>
                    </div>
                </Section>
            </div>
        </PortalLayout>
    );
}
