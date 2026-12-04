import { KeyboardIcon } from 'lucide-react';

import { cn } from '@/lib/utils';

interface ProductImageProps {
    name: string;
    /** The product's `photo_url`; a placeholder shows when there's none. */
    src: string | null;
    className?: string;
}

export function ProductImage({ name, src, className }: ProductImageProps) {
    if (src) {
        return (
            <img
                src={src}
                alt={name}
                loading="lazy"
                className={cn('aspect-[4/3] w-full rounded-xl bg-muted object-cover', className)}
            />
        );
    }

    return (
        <div
            role="img"
            aria-label={name}
            className={cn('flex aspect-[4/3] items-center justify-center rounded-xl bg-muted', className)}
        >
            <KeyboardIcon className="size-1/4 max-w-12 text-muted-foreground/50" aria-hidden="true" />
        </div>
    );
}
