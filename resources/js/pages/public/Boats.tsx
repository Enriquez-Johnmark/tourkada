import { BoatList } from '@/components/boat-list';
import { SitePage } from '@/components/site-page';
import type { BoatCard } from '@/types';

export default function Boats({ boats }: { boats: BoatCard[] }) {
    return (
        <SitePage
            title="A boat for only your group"
            intro="Choose a boat, a trip and a free day. Nobody else joins you."
        >
            <div className="mx-auto max-w-7xl px-5 pt-12 sm:px-8">
                {boats.length > 0 ? (
                    <BoatList boats={boats} heading="h2" />
                ) : (
                    <p className="text-lg">No boat is open for booking right now. Contact us and we'll help.</p>
                )}
            </div>
        </SitePage>
    );
}
