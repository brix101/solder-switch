import { Form, Link, usePage } from '@inertiajs/react';
import { CircleAlertIcon, ShoppingBagIcon } from 'lucide-react';

import { CartLineItem } from '@/components/cart/cart-line-item';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import { DiscountCodeForm } from '@/components/cart/discount-code-form';
import type { FlashData, SharedProps } from '@/types';

export default function CartShow() {
    const page = usePage<SharedProps>();
    const { cart } = page.props;
    const flash = page.flash as FlashData;

    return (
        <SiteLayout title="Cart">
            <section className="mx-auto max-w-6xl px-6 py-12">
                <h1 className="text-3xl font-semibold tracking-tight">Your cart</h1>

                {typeof flash?.error === 'string' && (
                    <Alert variant="destructive" className="mt-6">
                        <CircleAlertIcon />
                        <AlertDescription>{flash.error}</AlertDescription>
                    </Alert>
                )}

                {cart.lines.length === 0 ? (
                    <div className="mt-10 flex flex-col items-center gap-4 rounded-xl border border-dashed p-12 text-center text-muted-foreground">
                        <ShoppingBagIcon className="size-10 opacity-40" aria-hidden="true" />
                        <p>Your cart is empty.</p>
                        <Link href="/products" className={buttonVariants({ variant: 'outline' })}>
                            Browse keyboards
                        </Link>
                    </div>
                ) : (
                    <div className="mt-8 grid gap-8 lg:grid-cols-[1fr_22rem] lg:items-start">
                        <ul className="divide-y rounded-xl border px-4">
                            {cart.lines.map((line) => (
                                <CartLineItem key={line.product.id} line={line} />
                            ))}
                        </ul>

                        <Card>
                            <CardHeader>
                                <CardTitle>Summary</CardTitle>
                            </CardHeader>
                            <CardContent className="flex flex-col gap-2 text-sm">
                                <div className="flex justify-between text-muted-foreground">
                                    <span>Items</span>
                                    <span>{cart.count}</span>
                                </div>
                                <div className="flex justify-between text-muted-foreground">
                                    <span>Subtotal</span>
                                    <span className="tabular-nums">{formatPrice(cart.subtotal)}</span>
                                </div>
                                <DiscountCodeForm cart={cart} />
                                <div className="flex justify-between text-muted-foreground">
                                    <Link href="/shipping" className="underline-offset-4 hover:underline">
                                        Shipping (US only)
                                    </Link>
                                    <span className="tabular-nums">
                                        {cart.shipping > 0 ? formatPrice(cart.shipping) : 'Free'}
                                    </span>
                                </div>
                                <Separator className="my-2" />
                                <div className="flex justify-between text-base font-medium">
                                    <span>Total</span>
                                    <span>{formatPrice(cart.total)}</span>
                                </div>
                            </CardContent>
                            <CardFooter className="flex-col gap-2">
                                <Form action="/checkout" method="post" className="w-full">
                                    {({ processing }) => (
                                        <Button type="submit" size="lg" className="w-full" disabled={processing}>
                                            {processing && <Spinner />}
                                            Checkout
                                        </Button>
                                    )}
                                </Form>
                                <p className="text-center text-xs text-muted-foreground">
                                    You'll pay on Stripe's secure page.
                                </p>
                            </CardFooter>
                        </Card>
                    </div>
                )}
            </section>
        </SiteLayout>
    );
}
