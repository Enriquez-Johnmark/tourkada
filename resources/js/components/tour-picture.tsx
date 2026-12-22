import { cn } from 'cn';
import { IslandChart } from '@/components/island-chart';
import { photoSources } from '@/lib/pictures';
import type { Photo } from '@/types';

interface Props {
    photo: Photo | null | undefined;
    /** The name of the tour or post, which gives it a sea chart of its own until it has photos. */
    title: string;
    sizes: string;
    /** For the picture people see first. */
    eager?: boolean;
    className?: string;
    /** The trip whose photo moves here from the page before. */
    trip?: string;
}

export function TourPicture({ photo, title, sizes, eager, className, trip }: Props) {
    return (
        <div
            className={cn('overflow-hidden bg-(--brand-tint)', className)}
            style={trip ? { viewTransitionName: `trip-${trip}` } : undefined}
        >
            {photo ? (
                <img
                    {...photoSources(photo)}
                    sizes={sizes}
                    alt={photo.description}
                    loading={eager ? 'eager' : 'lazy'}
                    fetchPriority={eager ? 'high' : undefined}
                    className="size-full object-cover"
                />
            ) : (
                <IslandChart seed={title} />
            )}
        </div>
    );
}
