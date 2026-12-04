import { StarIcon } from 'lucide-react';

import { cn } from '@/lib/utils';

/** Five stars with `rating` of them filled, rounded to the nearest whole star. */
export function Stars({ rating, className }: { rating: number; className?: string }) {
    const filled = Math.round(rating);

    return (
        <span
            className={cn('inline-flex items-center gap-0.5', className)}
            role="img"
            aria-label={`${rating} out of 5 stars`}
        >
            {[1, 2, 3, 4, 5].map((star) => (
                <StarIcon
                    key={star}
                    aria-hidden="true"
                    className={cn(
                        'size-4',
                        star <= filled ? 'fill-amber-400 text-amber-400' : 'text-muted-foreground/40',
                    )}
                />
            ))}
        </span>
    );
}
