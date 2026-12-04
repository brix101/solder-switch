import { StarIcon } from 'lucide-react';
import { useState } from 'react';

import { cn } from '@/lib/utils';

/** Five radio buttons drawn as stars, submitted as `rating`. */
export function RatingInput({ defaultValue, invalid }: { defaultValue?: number; invalid?: boolean }) {
    const [value, setValue] = useState(defaultValue ?? 0);
    const [hovered, setHovered] = useState(0);
    const shown = hovered || value;

    return (
        <fieldset className="flex gap-1" aria-invalid={invalid || undefined} onMouseLeave={() => setHovered(0)}>
            <legend className="sr-only">Rating</legend>
            {[1, 2, 3, 4, 5].map((star) => (
                <label
                    key={star}
                    className="cursor-pointer rounded-sm has-focus-visible:ring-2 has-focus-visible:ring-ring"
                >
                    <input
                        type="radio"
                        name="rating"
                        value={star}
                        checked={value === star}
                        onChange={() => setValue(star)}
                        className="sr-only"
                        required
                    />
                    <StarIcon
                        aria-hidden="true"
                        onMouseEnter={() => setHovered(star)}
                        className={cn(
                            'size-7 transition-colors',
                            star <= shown ? 'fill-amber-400 text-amber-400' : 'text-muted-foreground/40',
                        )}
                    />
                    <span className="sr-only">
                        {star} {star === 1 ? 'star' : 'stars'}
                    </span>
                </label>
            ))}
        </fieldset>
    );
}
