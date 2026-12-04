import { KeyboardIcon } from 'lucide-react';

import { cn } from '@/lib/utils';

// TODO(product-photos): show the product's photo once uploads exist (Stage 1, Photos).
export function ProductImage({ name, className }: { name: string; className?: string }) {
    return (
        <div
            role="img"
            aria-label={name}
            className={cn('flex aspect-[4/3] items-center justify-center rounded-xl bg-muted', className)}
        >
            <KeyboardIcon className="size-12 text-muted-foreground/50" aria-hidden="true" />
        </div>
    );
}
