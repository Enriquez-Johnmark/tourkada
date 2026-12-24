import { type Place, PlaceList } from '@/components/place-list';
import { SitePage } from '@/components/site-page';

/** Every place the company goes to, or every country when it goes to several. */
export default function Destinations({ destinations }: { destinations: Place[] }) {
    return (
        <SitePage title="Where do you want to go?" intro="Choose one to see its trips, with their dates and prices.">
            <div className="mx-auto max-w-7xl px-5 pt-12 sm:px-8">
                <PlaceList places={destinations} headingAs="h2" />
            </div>
        </SitePage>
    );
}
