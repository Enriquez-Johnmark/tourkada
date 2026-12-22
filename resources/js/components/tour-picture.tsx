import { Weave } from '@/components/weave';
import { cn } from 'cn';
import { photoSources } from '@/lib/pictures';
import type { Photo } from '@/types';

interface Props {
    photo: Photo | null | undefined;
    /** The name of the tour or post, which gives it a mat of its own until it has photos. */
    title: string;
    sizes: string;
    /** For the picture people see first. */
    eager?: boolean;
    className?: string;
}

export function TourPicture({ photo, title, sizes, eager, className }: Props) {
    return (
        <div className={cn('overflow-hidden bg-(--brand-tint)', className)}>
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
                <Weave seed={title} />
            )}
        </div>
    );
}
