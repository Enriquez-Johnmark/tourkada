import { Weave } from '@/components/weave';
import { cn } from 'cn';
import { photoSources } from '@/lib/pictures';
import type { PackagePhoto } from '@/types';

interface Props {
    photo: PackagePhoto | null | undefined;
    /** The tour's name, which gives it a mat of its own until it has photos. */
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
                    className="size-full object-cover"
                />
            ) : (
                <Weave seed={title} />
            )}
        </div>
    );
}
