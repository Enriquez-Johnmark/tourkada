import { Play } from 'lucide-react';
import { useState } from 'react';
import { TourPicture } from '@/components/tour-picture';
import type { Photo, Video } from '@/types';

/** Each video waits behind a photo of the trip. Nothing comes from YouTube or Vimeo before a guest presses play. */
export function Videos({ videos, photos, trip }: { videos: Video[]; photos: Photo[]; trip: string }) {
    const [playing, setPlaying] = useState<string[]>([]);

    return (
        <ul className={videos.length > 1 ? 'grid gap-6 sm:grid-cols-2' : 'grid'}>
            {videos.map((video, index) => (
                <li key={video.src} className="grid content-start gap-2">
                    {playing.includes(video.src) ? (
                        <iframe
                            src={video.src}
                            title={video.title}
                            // The button is gone, so the keyboard goes on from the video...
                            ref={(frame) => frame?.focus()}
                            allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
                            referrerPolicy="strict-origin-when-cross-origin"
                            className="aspect-video w-full rounded-3xl bg-black"
                        />
                    ) : (
                        <button
                            type="button"
                            onClick={() => setPlaying([...playing, video.src])}
                            className="group relative overflow-hidden rounded-3xl text-left outline-none focus-visible:ring-[3px] focus-visible:ring-ring focus-visible:ring-offset-2"
                        >
                            <TourPicture
                                photo={photos[(index + 1) % Math.max(photos.length, 1)]}
                                title={`${trip} ${video.title}`}
                                sizes="(min-width: 64rem) 45rem, 100vw"
                                className="aspect-video"
                            />
                            <span className="absolute inset-0 grid place-items-center bg-black/25">
                                <span className="grid size-18 place-items-center rounded-full bg-white text-primary transition-transform group-hover:scale-105 motion-reduce:transition-none">
                                    <Play aria-hidden="true" className="ml-1 size-8 fill-current" />
                                </span>
                            </span>
                            <span className="sr-only">Play the video: {video.title}</span>
                        </button>
                    )}
                    <p className="flex flex-wrap justify-between gap-x-4">
                        <span className="font-medium">{video.title}</span>
                        <span className="text-muted-foreground">Plays from {video.site}</span>
                    </p>
                </li>
            ))}
        </ul>
    );
}
