import { Link, useForm } from '@inertiajs/react';
import { Field, FieldError } from '@/components/field';
import { SaveBar, Section } from '@/components/form-section';
import { type Place, PlaceList } from '@/components/place-list';
import { paint, ScreenPreview } from '@/components/screen-preview';
import { type FirstPage, SiteHero } from '@/components/site-hero';
import { type Tour, TourList } from '@/components/tour-card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { photoSources } from '@/lib/pictures';
import { type ThemeName, themes } from '@/lib/themes';

interface Props {
    theme: ThemeName;
    color: string | null;
    first_page: FirstPage;
    tours: Tour[];
    places: Place[];
    today: string;
}

const noFilters = { date: null, guests: 1, country: null, place: null, kind: null, length: null };
const isColor = (text: string) => /^#[0-9a-f]{6}$/i.test(text);

export default function SiteLook({ theme, color, first_page, tours, places, today }: Props) {
    const form = useForm({ theme, brand_color: color ?? themes[0]!.colors[0]![1] });
    const { data, setData, errors } = form;
    const chosen = themes.find(({ id }) => id === data.theme) ?? themes[0]!;
    // While someone is still typing a color, the preview keeps the saved one...
    const shown = isColor(data.brand_color) ? data.brand_color : (color ?? chosen.colors[0]![1]);

    return (
        <PortalLayout
            title="Look of your site"
            actions={
                <>
                    <Button asChild variant="outline">
                        <a href="/">See your site</a>
                    </Button>
                    <Button asChild variant="outline">
                        <Link href="/settings/site">Back to pages</Link>
                    </Button>
                </>
            }
        >
            <p className="max-w-prose">
                Choose a theme and a color. Your trips, photos and words stay the same, and you can change the look at
                any time.
            </p>
            <form
                className="grid gap-10"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put('/settings/site/look', { preserveScroll: true, onError: focusFirstError });
                }}
            >
                <fieldset className="grid gap-4">
                    <legend className="mb-4 font-semibold">Theme</legend>
                    <div className="grid gap-4 sm:grid-cols-2">
                        {themes.map(({ id, name, description }) => (
                            <label
                                key={id}
                                className="grid cursor-pointer grid-rows-[auto_1fr] overflow-hidden rounded-lg border bg-card has-checked:border-primary has-checked:ring-2 has-checked:ring-primary has-focus-visible:ring-[3px] has-focus-visible:ring-ring"
                            >
                                <Sample theme={id} color={shown} />
                                <span className="flex items-start gap-3 border-t p-4">
                                    <input
                                        type="radio"
                                        name="theme"
                                        value={id}
                                        checked={data.theme === id}
                                        onChange={() => setData('theme', id)}
                                        className="mt-1 size-4 shrink-0 accent-(--primary)"
                                    />
                                    <span className="grid gap-0.5">
                                        <span className="font-medium">{name}</span>
                                        <span className="text-sm text-muted-foreground">{description}</span>
                                    </span>
                                </span>
                            </label>
                        ))}
                    </div>
                    <FieldError message={errors.theme} />
                </fieldset>
                <Section title="Color">
                    <div className="grid gap-2">
                        <p id="suits" className="text-sm font-medium">
                            Suits {chosen.name}
                        </p>
                        <ul aria-labelledby="suits" className="flex flex-wrap gap-2">
                            {chosen.colors.map(([name, color]) => (
                                <li key={color}>
                                    <Button
                                        type="button"
                                        variant="outline"
                                        aria-pressed={data.brand_color.toLowerCase() === color}
                                        className="aria-pressed:border-primary aria-pressed:ring-1 aria-pressed:ring-primary"
                                        onClick={() => setData('brand_color', color)}
                                    >
                                        <span
                                            aria-hidden="true"
                                            className="size-4 rounded-full"
                                            style={{ background: color }}
                                        />
                                        {name}
                                    </Button>
                                </li>
                            ))}
                        </ul>
                    </div>
                    <Field
                        id="brand_color"
                        label="Your own color"
                        hint="For buttons and links, also in the pages of your staff. Dark enough to read white text on it."
                        error={errors.brand_color}
                    >
                        <div className="flex items-center gap-2">
                            <input
                                type="color"
                                aria-label="Pick your own color"
                                className="size-9 shrink-0 cursor-pointer rounded-md border border-input bg-card p-1"
                                value={shown}
                                onChange={(event) => setData('brand_color', event.target.value)}
                            />
                            <Input
                                id="brand_color"
                                required
                                maxLength={7}
                                spellCheck={false}
                                className="max-w-32"
                                aria-invalid={errors.brand_color ? true : undefined}
                                value={data.brand_color}
                                onChange={(event) => setData('brand_color', event.target.value)}
                            />
                        </div>
                    </Field>
                </Section>
                <section aria-labelledby="preview" className="grid gap-3">
                    <h2 id="preview" className="font-semibold">
                        Your site in {chosen.name}
                    </h2>
                    <ScreenPreview theme={data.theme} color={shown}>
                        <SiteHero
                            words={first_page}
                            photo={
                                first_page.photo && {
                                    ...photoSources(first_page.photo),
                                    alt: first_page.photo.description,
                                }
                            }
                            tours={tours}
                            filters={noFilters}
                            today={today}
                            headlineAs="p"
                        />
                        <div className="mx-auto grid max-w-7xl gap-24 px-5 pt-20 pb-12 sm:px-8">
                            {tours.length > 0 && <TourList tours={tours.slice(0, 3)} canBook />}
                            {places.length > 0 && (
                                <div className="grid gap-10">
                                    <h2 className="text-[clamp(1.875rem,4vw,3rem)] font-bold leading-tight tracking-[-0.03em]">
                                        Where we go
                                    </h2>
                                    <PlaceList places={places} />
                                </div>
                            )}
                        </div>
                    </ScreenPreview>
                    <p className="text-sm text-muted-foreground">
                        How it looks on a screen like yours. Nobody else sees it until you save.
                    </p>
                </section>
                <SaveBar label="Save look" processing={form.processing} />
            </form>
        </PortalLayout>
    );
}

/** A few words, a button and a corner of a photo, in this theme. */
function Sample({ theme, color }: { theme: ThemeName; color: string }) {
    return (
        <span
            aria-hidden="true"
            data-theme={theme}
            style={paint(color)}
            className="site grid grid-cols-[1fr_6rem] items-center gap-4 p-5"
        >
            <span className="grid justify-items-start gap-3">
                <span className="sample-heading font-display text-3xl leading-none font-bold">Go to sea</span>
                <span className="text-sm text-muted-foreground">3 days from ₱8,950</span>
                <span className="rounded-pill bg-primary px-4 py-2 text-sm font-semibold text-primary-foreground">
                    See trips
                </span>
            </span>
            <span className="grid aspect-square items-end rounded-3xl bg-(--brand-line) p-2.5">
                <span className="font-place text-xl leading-none font-bold">Bohol</span>
            </span>
        </span>
    );
}
