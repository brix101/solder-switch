import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { useState } from 'react';

import { ProductImage } from '@/components/product-image';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/utils';
import type { ProductPhoto } from '@/types';

/**
 * The product page's photos: a large one, thumbnails to switch between them, and a full-screen
 * view when the large one is clicked.
 */
export function ProductGallery({ name, photos }: { name: string; photos: ProductPhoto[] }) {
    const [index, setIndex] = useState(0);
    const [zoomed, setZoomed] = useState(false);
    const shown = photos[index] ?? photos[0];

    function step(by: number) {
        setIndex((current) => (current + by + photos.length) % photos.length);
    }

    if (!shown) {
        return <ProductImage name={name} src={null} />;
    }

    return (
        <div className="flex flex-col gap-3">
            <button
                type="button"
                onClick={() => setZoomed(true)}
                className="block cursor-zoom-in rounded-xl focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                aria-label={`Enlarge photo ${index + 1} of ${photos.length}`}
            >
                <ProductImage name={name} src={shown.url} />
            </button>

            {photos.length > 1 && (
                <ul className="grid grid-cols-5 gap-2" aria-label="Photos">
                    {photos.map((photo, position) => (
                        <li key={photo.id}>
                            <button
                                type="button"
                                onClick={() => setIndex(position)}
                                aria-label={`Photo ${position + 1} of ${photos.length}`}
                                aria-current={position === index ? 'true' : undefined}
                                className={cn(
                                    'block w-full overflow-hidden rounded-lg ring-offset-2 ring-offset-background transition focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
                                    position === index ? 'ring-2 ring-primary' : 'opacity-70 hover:opacity-100',
                                )}
                            >
                                <ProductImage name="" src={photo.thumb_url} className="rounded-lg" />
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            <Dialog open={zoomed} onOpenChange={setZoomed}>
                <DialogContent
                    className="max-h-[95vh] w-auto max-w-[95vw] gap-0 p-2 sm:max-w-[95vw]"
                    onKeyDown={(event) => {
                        if (photos.length < 2) return;
                        if (event.key === 'ArrowLeft') step(-1);
                        if (event.key === 'ArrowRight') step(1);
                    }}
                >
                    <DialogTitle className="sr-only">
                        {name}, photo {index + 1} of {photos.length}
                    </DialogTitle>
                    <img
                        src={shown.url}
                        alt={name}
                        className="max-h-[calc(95vh-1rem)] max-w-[calc(95vw-1rem)] rounded-lg object-contain"
                    />
                    {photos.length > 1 && (
                        <>
                            <Button
                                variant="secondary"
                                size="icon"
                                className="absolute top-1/2 left-4 -translate-y-1/2 rounded-full"
                                onClick={() => step(-1)}
                                aria-label="Previous photo"
                            >
                                <ChevronLeftIcon />
                            </Button>
                            <Button
                                variant="secondary"
                                size="icon"
                                className="absolute top-1/2 right-4 -translate-y-1/2 rounded-full"
                                onClick={() => step(1)}
                                aria-label="Next photo"
                            >
                                <ChevronRightIcon />
                            </Button>
                            <p className="absolute bottom-4 left-1/2 -translate-x-1/2 rounded-full bg-background/80 px-3 py-1 text-xs tabular-nums">
                                {index + 1} / {photos.length}
                            </p>
                        </>
                    )}
                </DialogContent>
            </Dialog>
        </div>
    );
}
