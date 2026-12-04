import { Link, usePage } from '@inertiajs/react';
import { ShoppingBagIcon } from 'lucide-react';
import { useEffect, useState } from 'react';

import { CartLineItem } from '@/components/cart/cart-line-item';
import { Badge } from '@/components/ui/badge';
import { Button, buttonVariants } from '@/components/ui/button';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetFooter,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
import { formatPrice } from '@/lib/money';
import type { FlashData, SharedProps } from '@/types';

/** The header's cart button and the drawer it opens. Opens by itself after "Add to cart". */
export function CartSheet() {
    const page = usePage<SharedProps>();
    const { cart } = page.props;
    const flash = page.flash as FlashData;
    const [open, setOpen] = useState(false);

    useEffect(() => {
        if (typeof flash?.cartAdded === 'string') {
            setOpen(true);
        }
    }, [flash]);

    return (
        <Sheet open={open} onOpenChange={setOpen}>
            <SheetTrigger
                render={
                    <Button variant="ghost" size="icon" className="relative" aria-label={`Cart, ${cart.count} items`} />
                }
            >
                <ShoppingBagIcon />
                {cart.count > 0 && (
                    <Badge className="absolute -top-1 -right-1 h-4 min-w-4 px-1 text-[10px] tabular-nums">
                        {cart.count}
                    </Badge>
                )}
            </SheetTrigger>

            <SheetContent className="w-full sm:max-w-md">
                <SheetHeader>
                    <SheetTitle>Your cart</SheetTitle>
                    <SheetDescription>
                        {typeof flash?.cartAdded === 'string'
                            ? `${flash.cartAdded} was added.`
                            : `${cart.count} ${cart.count === 1 ? 'item' : 'items'}`}
                    </SheetDescription>
                </SheetHeader>

                {cart.lines.length === 0 ? (
                    <div className="flex flex-1 flex-col items-center justify-center gap-3 px-4 text-center text-muted-foreground">
                        <ShoppingBagIcon className="size-10 opacity-40" aria-hidden="true" />
                        <p>Your cart is empty.</p>
                        <Link
                            href="/products"
                            className={buttonVariants({ variant: 'outline' })}
                            onClick={() => setOpen(false)}
                        >
                            Browse keyboards
                        </Link>
                    </div>
                ) : (
                    <>
                        <ul className="flex-1 divide-y overflow-y-auto px-4">
                            {cart.lines.map((line) => (
                                <CartLineItem key={line.product.id} line={line} />
                            ))}
                        </ul>

                        <SheetFooter className="border-t">
                            <div className="flex items-center justify-between font-medium">
                                <span>Total</span>
                                <span>{formatPrice(cart.total)}</span>
                            </div>
                            <Link
                                href="/cart"
                                className={buttonVariants({ size: 'lg' })}
                                onClick={() => setOpen(false)}
                            >
                                View cart
                            </Link>
                        </SheetFooter>
                    </>
                )}
            </SheetContent>
        </Sheet>
    );
}
