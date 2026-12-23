import { ArrowLeft, ArrowRight, Images, X } from 'lucide-react';
import { useRef, useState } from 'react';
import { TourPicture } from '@/components/tour-picture';
import { Button } from '@/components/ui/button';
import { photoSources } from '@/lib/pictures';
import { cn } from 'cn';
import type { PackagePhoto } from '@/types';

/** How many photos the page has room for on a wide screen. The rest are in the viewer. */
const ON_PAGE = 5;

/** Where each photo goes on a wide screen, for each number of photos. */
const places: Record<number, string[]> = {
    2: ['md:col-span-3', 'md:col-span-1'],
    3: ['md:col-span-3', '', ''],
    4: ['md:col-span-2', 'md:col-span-2', '', ''],
    5: ['md:col-span-2', '', '', '', ''],
};

interface Props {
    photos: PackagePhoto[];
    title: string;
    trip: string;
}

/** A tour's photos: side by side on a wide screen, and a row to swipe through on a phone. Each opens the viewer. */
export function Gallery({ photos, title, trip }: Props) {
    const viewer = useRef<HTMLDialogElement>(null);
    const [open, setOpen] = useState(0);
    const place = places[Math.min(photos.length, ON_PAGE)] ?? [];

    if (photos.length === 0) {
        return (
            <TourPicture
                photo={null}
                title={title}
                trip={trip}
                sizes="92vw"
                className="aspect-[3/2] rounded-3xl md:aspect-[3/1] md:rounded-4xl"
            />
        );
    }

    return (
        <div className="relative">
            <ul
                aria-label="Photos"
                className={cn(
                    '-mx-5 flex snap-x snap-mandatory scroll-px-5 gap-3 overflow-x-auto px-5 [scrollbar-width:none] sm:-mx-8 sm:scroll-px-8 sm:px-8 md:mx-0 md:grid md:h-[clamp(24rem,42vw,36rem)] md:overflow-visible md:px-0 print:mx-0 print:block print:h-72 print:px-0',
                    photos.length > 1 && 'md:grid-cols-4 md:grid-rows-2',
                )}
            >
                {photos.map((photo, index) => (
                    <li
                        key={photo.id}
                        className={cn(
                            'shrink-0 snap-start md:w-auto',
                            photos.length > 1 ? 'w-[86%]' : 'w-full',
                            (index === 0 || photos.length === 2) && 'md:row-span-2',
                            place[index],
                            index >= ON_PAGE && 'md:hidden',
                            // One is enough on paper...
                            index === 0 ? 'print:h-full print:w-full' : 'print:hidden',
                        )}
                    >
                        <button
                            type="button"
                            className="block size-full cursor-zoom-in overflow-hidden rounded-3xl outline-none focus-visible:ring-[3px] focus-visible:ring-ring focus-visible:ring-offset-2"
                            onClick={() => {
                                setOpen(index);
                                viewer.current?.showModal();
                            }}
                        >
                            <TourPicture
                                photo={photo}
                                title={title}
                                trip={index === 0 ? trip : undefined}
                                sizes={index === 0 ? mainSizes(photos.length) : '(min-width: 768px) 32vw, 80vw'}
                                eager={index === 0}
                                className="aspect-[4/3] md:aspect-auto md:h-full print:aspect-auto print:h-full"
                            />
                        </button>
                    </li>
                ))}
            </ul>
            {photos.length > 1 && (
                <Button
                    type="button"
                    variant="outline"
                    className="absolute right-4 bottom-4 h-11 border-0 text-base has-[>svg]:px-5 shadow-float max-md:hidden print:hidden"
                    onClick={() => {
                        setOpen(0);
                        viewer.current?.showModal();
                    }}
                >
                    <Images aria-hidden="true" className="size-5" />
                    See all {photos.length} photos
                </Button>
            )}
            <Viewer dialog={viewer} photos={photos} title={title} index={open} onMove={setOpen} />
        </div>
    );
}

/** The same as in `public::tours::show`, which asks for this photo before the page is drawn. */
function mainSizes(count: number): string {
    return count > 1 ? '(min-width: 768px) 62vw, 80vw' : '92vw';
}

interface ViewerProps {
    dialog: React.RefObject<HTMLDialogElement | null>;
    photos: PackagePhoto[];
    title: string;
    index: number;
    onMove: (index: number) => void;
}

function Viewer({ dialog, photos, title, index, onMove }: ViewerProps) {
    const photo = photos[index];
    const move = (steps: number) => onMove((index + steps + photos.length) % photos.length);
    const control =
        'grid size-12 place-items-center rounded-pill bg-white/15 outline-none transition-colors hover:bg-white/30 focus-visible:ring-[3px] focus-visible:ring-white';

    return (
        <dialog
            ref={dialog}
            aria-label={`Photos of ${title}`}
            className="m-0 h-dvh max-h-none w-screen max-w-none bg-black text-white"
            onKeyDown={(event) => {
                if (event.key === 'ArrowLeft') {
                    move(-1);
                } else if (event.key === 'ArrowRight') {
                    move(1);
                }
            }}
        >
            <div className="grid h-full grid-rows-[auto_1fr_auto] gap-3 p-3 sm:p-5">
                <div className="flex items-center justify-between">
                    <p className="px-2 font-medium tabular-nums" aria-live="polite">
                        {index + 1} of {photos.length}
                    </p>
                    <button
                        type="button"
                        aria-label="Close"
                        className={control}
                        onClick={() => dialog.current?.close()}
                    >
                        <X aria-hidden="true" />
                    </button>
                </div>
                <div className="relative min-h-0">
                    {photo && (
                        <img
                            key={photo.id}
                            {...photoSources(photo)}
                            sizes="100vw"
                            alt={photo.description}
                            loading="lazy"
                            className="absolute inset-0 size-full object-contain"
                        />
                    )}
                </div>
                <div className="flex items-center justify-between gap-4">
                    <p className="max-w-prose px-2">{photo?.description}</p>
                    {photos.length > 1 && (
                        <div className="flex shrink-0 gap-2">
                            <button
                                type="button"
                                aria-label="Photo before"
                                className={control}
                                onClick={() => move(-1)}
                            >
                                <ArrowLeft aria-hidden="true" />
                            </button>
                            <button type="button" aria-label="Next photo" className={control} onClick={() => move(1)}>
                                <ArrowRight aria-hidden="true" />
                            </button>
                        </div>
                    )}
                </div>
            </div>
        </dialog>
    );
}
