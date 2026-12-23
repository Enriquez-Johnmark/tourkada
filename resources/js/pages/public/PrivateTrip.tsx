import { useForm } from '@inertiajs/react';
import { Field } from '@/components/field';
import { SitePage } from '@/components/site-page';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { focusFirstError } from '@/lib/forms';

interface Props {
    tours: { id: number; title: string }[];
    /** The trip they came from. */
    chosen: number | null;
    today: string;
}

const OTHER = 'other';

/** Where a family, school or office asks for a trip of their own. */
export default function PrivateTrip({ tours, chosen, today }: Props) {
    const form = useForm({
        tour_package_id: chosen,
        day: '',
        guests: '',
        name: '',
        email: '',
        phone: '',
        text: '',
        website: '',
    });
    const { data, setData, errors } = form;

    return (
        <SitePage
            title="A trip for only your group"
            intro="Tell us where, when and how many. We answer with a price and a link to book."
        >
            <form
                className="mx-auto grid max-w-7xl gap-6 px-5 pt-10 sm:px-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/private-trips', { onError: focusFirstError });
                }}
            >
                <div className="grid max-w-2xl gap-6">
                    <Field id="tour_package_id" label="Trip" error={errors.tour_package_id}>
                        <Select
                            value={data.tour_package_id === null ? OTHER : String(data.tour_package_id)}
                            onValueChange={(value) =>
                                setData('tour_package_id', value === OTHER ? null : Number(value))
                            }
                        >
                            <SelectTrigger
                                id="tour_package_id"
                                className="h-12! w-full text-base"
                                aria-invalid={errors.tour_package_id ? true : undefined}
                            >
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                {tours.map((tour) => (
                                    <SelectItem key={tour.id} value={String(tour.id)} className="min-h-11 text-base">
                                        {tour.title}
                                    </SelectItem>
                                ))}
                                <SelectItem value={OTHER} className="min-h-11 text-base">
                                    Something else, described below
                                </SelectItem>
                            </SelectContent>
                        </Select>
                    </Field>
                    <div className="grid gap-6 sm:grid-cols-2">
                        <Field
                            id="day"
                            label="Day you want to leave (optional)"
                            hint="Leave it empty if you don't know yet."
                            error={errors.day}
                        >
                            <Input
                                id="day"
                                type="date"
                                className="h-12 text-base"
                                min={today}
                                aria-invalid={errors.day ? true : undefined}
                                value={data.day}
                                onChange={(event) => setData('day', event.target.value)}
                            />
                        </Field>
                        <Field id="guests" label="How many of you?" error={errors.guests}>
                            <Input
                                id="guests"
                                type="number"
                                className="h-12 text-base"
                                required
                                min={1}
                                max={1000}
                                aria-invalid={errors.guests ? true : undefined}
                                value={data.guests}
                                onChange={(event) => setData('guests', event.target.value)}
                            />
                        </Field>
                        <Field id="name" label="Your name" error={errors.name}>
                            <Input
                                id="name"
                                className="h-12 text-base"
                                required
                                maxLength={150}
                                autoComplete="name"
                                aria-invalid={errors.name ? true : undefined}
                                value={data.name}
                                onChange={(event) => setData('name', event.target.value)}
                            />
                        </Field>
                        <Field id="phone" label="Phone number (optional)" error={errors.phone}>
                            <Input
                                id="phone"
                                type="tel"
                                className="h-12 text-base"
                                maxLength={40}
                                autoComplete="tel"
                                aria-invalid={errors.phone ? true : undefined}
                                value={data.phone}
                                onChange={(event) => setData('phone', event.target.value)}
                            />
                        </Field>
                    </div>
                    <Field id="email" label="Email address" hint="We send our answer here." error={errors.email}>
                        <Input
                            id="email"
                            type="email"
                            className="h-12 text-base"
                            required
                            maxLength={255}
                            autoComplete="email"
                            aria-invalid={errors.email ? true : undefined}
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                        />
                    </Field>
                    <Field
                        id="text"
                        label="What should we know? (optional)"
                        hint="Such as ages, what you'd like to see, or where you stay."
                        error={errors.text}
                    >
                        <Textarea
                            id="text"
                            className="text-base"
                            rows={5}
                            maxLength={4000}
                            aria-invalid={errors.text ? true : undefined}
                            value={data.text}
                            onChange={(event) => setData('text', event.target.value)}
                        />
                    </Field>
                    <div hidden>
                        <label htmlFor="website">Leave this empty</label>
                        <input
                            id="website"
                            tabIndex={-1}
                            autoComplete="off"
                            value={data.website}
                            onChange={(event) => setData('website', event.target.value)}
                        />
                    </div>
                    <Button type="submit" className="h-12 w-fit px-6 text-base" disabled={form.processing}>
                        {form.processing ? 'Sending…' : 'Ask for this trip'}
                    </Button>
                </div>
            </form>
        </SitePage>
    );
}
