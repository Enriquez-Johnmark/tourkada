import { Plus, X } from 'lucide-react';
import { FieldError } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { VideoLink } from '@/types';

export type VideoItem = VideoLink & {
    /** Tells the rows apart while someone changes them. */
    key: string;
};

let nextKey = 0;

export function videoItems(links: VideoLink[]): VideoItem[] {
    return links.map(({ title, url }) => ({ title, url, key: `video-${nextKey++}` }));
}

export function videoLinks(items: VideoItem[]): VideoLink[] {
    return items.map(({ title, url }) => ({ title, url }));
}

interface Props {
    videos: VideoItem[];
    errors: Record<string, string | undefined>;
    onChange: (videos: VideoItem[]) => void;
}

/** Links of videos on YouTube or Vimeo. */
export function VideoFields({ videos, errors, onChange }: Props) {
    const change = (key: string, changes: Partial<VideoItem>) =>
        onChange(videos.map((item) => (item.key === key ? { ...item, ...changes } : item)));

    return (
        <div className="grid gap-3">
            <div>
                <p className="text-sm font-medium">Videos (optional)</p>
                <p className="text-xs text-muted-foreground">
                    Up to 4, from YouTube or Vimeo. A video starts only when a guest presses it.
                </p>
            </div>
            {videos.map(({ key, title, url }, index) => {
                const error = (field: string) => errors[`videos.${index}.${field}`];

                return (
                    <div key={key} className="grid gap-1">
                        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-end gap-2 sm:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_auto]">
                            <div className="col-span-2 grid gap-2 sm:col-span-1">
                                <Label htmlFor={`${key}-url`}>Link of the video</Label>
                                <Input
                                    id={`${key}-url`}
                                    inputMode="url"
                                    autoComplete="off"
                                    aria-invalid={error('url') ? true : undefined}
                                    required
                                    maxLength={300}
                                    value={url}
                                    onChange={(event) => change(key, { url: event.target.value })}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor={`${key}-title`}>Title of the video</Label>
                                <Input
                                    id={`${key}-title`}
                                    aria-invalid={error('title') ? true : undefined}
                                    required
                                    maxLength={80}
                                    value={title}
                                    onChange={(event) => change(key, { title: event.target.value })}
                                />
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                aria-label={`Remove video ${index + 1}`}
                                onClick={() => onChange(videos.filter((item) => item.key !== key))}
                            >
                                <X />
                            </Button>
                        </div>
                        <FieldError message={error('url') ?? error('title')} />
                    </div>
                );
            })}
            <FieldError message={errors.videos} />
            {videos.length < 4 && (
                <div>
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        onClick={() => onChange([...videos, ...videoItems([{ title: '', url: '' }])])}
                    >
                        <Plus />
                        Add a video
                    </Button>
                </div>
            )}
        </div>
    );
}
