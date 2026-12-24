import { Link, useForm } from '@inertiajs/react';
import { FieldError } from '@/components/field';
import { RadioChoice } from '@/components/radio-choice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PortalLayout } from '@/layouts/portal-layout';
import { focusFirstError } from '@/lib/forms';
import { reachNames } from '@/lib/format';
import type { PlaceText, TripReach } from '@/types';

interface Props {
    /** Empty until the company chooses. */
    reach: TripReach | null;
    places: PlaceText[];
}

export default function Index({ reach, places }: Props) {
    return (
        <PortalLayout
            title="Where you run trips"
            actions={
                <Button asChild variant="outline">
                    <Link href="/settings">Back to settings</Link>
                </Button>
            }
        >
            <ReachForm reach={reach} />
            <h2 className="pt-4 font-semibold">Your places</h2>
            <p className="max-w-prose">
                Every place you go to has its own page on your site. Say in a few sentences what travellers find there,
                and why you like to take them.
            </p>
            {places.length === 0 ? (
                <p className="max-w-prose text-muted-foreground">
                    No package names a place yet. Write one under Place in{' '}
                    <Link href="/packages" className="underline underline-offset-4">
                        your packages
                    </Link>
                    , such as Bohol.
                </p>
            ) : (
                <ul className="divide-y rounded-lg border bg-card">
                    {places.map(({ name, slug, body, has_page }) => (
                        <li
                            key={slug}
                            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3"
                        >
                            <div className="grid min-w-0 flex-1 basis-60 gap-1">
                                <h3 className="flex flex-wrap items-center gap-2 font-medium break-words">
                                    {name}
                                    {!has_page && <Badge variant="secondary">Not on your site</Badge>}
                                </h3>
                                <p className="line-clamp-2 text-sm text-muted-foreground">{body ?? 'No text yet'}</p>
                            </div>
                            <Button variant="outline" asChild>
                                <Link href={`/settings/site/places/${slug}/edit`}>
                                    {body ? 'Edit' : 'Write'}
                                    <span className="sr-only"> the text about {name}</span>
                                </Link>
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </PortalLayout>
    );
}

/** What visitors of the site find with each choice. */
const choices: Record<TripReach, string> = {
    one_area: 'Such as only Palawan, or only Bohol. Your site shows your trips first, without a menu of places.',
    one_country: 'Such as Bohol, Cebu and Palawan. Your site has a Destinations menu with your places.',
    several_countries:
        'Such as the Philippines, Vietnam and Japan. Destinations shows your countries, then the places in each. Your packages ask which country they go to.',
};

function ReachForm({ reach }: { reach: TripReach | null }) {
    const form = useForm<{ trip_reach: TripReach | null }>({ trip_reach: reach });
    const { trip_reach } = form.data;

    return (
        <form
            className="grid justify-items-start gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.put('/settings/site/places', { preserveScroll: true, onError: focusFirstError });
            }}
        >
            <fieldset className="grid max-w-prose">
                <legend className="sr-only">Where do you run trips?</legend>
                {(Object.keys(choices) as TripReach[]).map((id) => (
                    <RadioChoice
                        key={id}
                        name="trip_reach"
                        title={reachNames[id]}
                        checked={trip_reach === id}
                        onSelect={() => form.setData('trip_reach', id)}
                    >
                        {choices[id]}
                    </RadioChoice>
                ))}
                <FieldError message={form.errors.trip_reach} />
            </fieldset>
            {trip_reach === 'several_countries' && (
                <p className="max-w-prose text-sm">
                    Prices are in Philippine pesos and times are Philippine time, but a trip abroad follows the clock
                    there. The map of a trip covers only the Philippines for now.
                </p>
            )}
            <Button type="submit" disabled={form.processing || trip_reach === null}>
                Save
            </Button>
            <p className="max-w-prose text-sm text-muted-foreground">
                You can change this at any time. Your trips, places and texts all stay.
            </p>
        </form>
    );
}
