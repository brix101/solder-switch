import { Link, router } from '@inertiajs/react';
import { MinusIcon, PlusIcon, Trash2Icon } from 'lucide-react';

import { ProductImage } from '@/components/product-image';
import { Button } from '@/components/ui/button';
import { formatPrice } from '@/lib/money';
import type { CartLine } from '@/types';

interface CartLineItemProps {
    line: CartLine;
}

/** One product in the cart, with quantity controls. Used by the cart drawer and the cart page. */
export function CartLineItem({ line }: CartLineItemProps) {
    const { product, quantity } = line;
    const url = `/cart/items/${product.slug}`;

    // Setting the quantity to 0 removes the item, so the minus button doubles as "remove the last one".
    const setQuantity = (next: number) => router.put(url, { quantity: next }, { preserveScroll: true });
    const remove = () => router.delete(url, { preserveScroll: true });

    return (
        <li className="flex gap-4 py-4">
            <Link href={`/products/${product.slug}`} className="w-20 shrink-0">
                <ProductImage name={product.name} src={product.photo_url} className="rounded-lg" />
            </Link>

            <div className="flex min-w-0 flex-1 flex-col gap-2">
                <div className="flex items-start justify-between gap-2">
                    <Link href={`/products/${product.slug}`} className="truncate font-medium hover:underline">
                        {product.name}
                    </Link>
                    <span className="font-medium">{formatPrice(line.line_total)}</span>
                </div>

                <span className="text-muted-foreground">{formatPrice(product.price)} each</span>

                <div className="flex items-center gap-1">
                    <Button
                        variant="outline"
                        size="icon-sm"
                        aria-label={`One fewer ${product.name}`}
                        onClick={() => setQuantity(quantity - 1)}
                    >
                        <MinusIcon />
                    </Button>
                    <span className="w-8 text-center tabular-nums" aria-label="Quantity">
                        {quantity}
                    </span>
                    <Button
                        variant="outline"
                        size="icon-sm"
                        aria-label={`One more ${product.name}`}
                        disabled={quantity >= product.stock}
                        title={quantity >= product.stock ? `Only ${product.stock} in stock` : undefined}
                        onClick={() => setQuantity(quantity + 1)}
                    >
                        <PlusIcon />
                    </Button>

                    <Button
                        variant="ghost"
                        size="icon-sm"
                        className="ml-auto text-muted-foreground"
                        aria-label={`Remove ${product.name}`}
                        onClick={remove}
                    >
                        <Trash2Icon />
                    </Button>
                </div>
            </div>
        </li>
    );
}
