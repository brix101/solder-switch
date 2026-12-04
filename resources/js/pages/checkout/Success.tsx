import { Link, usePoll } from '@inertiajs/react';
import { CircleCheckIcon } from 'lucide-react';
import { useEffect } from 'react';

import { Badge } from '@/components/ui/badge';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import { OrderCharges } from '@/components/orders/order-charges';
import { ShippingAddress } from '@/components/orders/shipping-address';
import type { Order, OrderItem } from '@/types';

interface Props {
    order: Order;
    items: OrderItem[];
}

export default function CheckoutSuccess({ order, items }: Props) {
    const paid = order.status === 'paid';

    // Stripe's webhook usually lands within a second or two; check again until it has.
    const { stop } = usePoll(2000, { only: ['order'] }, { autoStart: !paid });
    useEffect(() => {
        if (paid) {
            stop();
        }
    }, [paid, stop]);

    return (
        <SiteLayout title="Thank you">
            <section className="mx-auto max-w-xl px-6 py-16">
                <Card>
                    <CardHeader className="items-center text-center">
                        {paid ? (
                            <CircleCheckIcon className="mx-auto size-10 text-primary" aria-hidden="true" />
                        ) : (
                            <Spinner className="mx-auto size-8" />
                        )}
                        <CardTitle className="text-2xl">
                            {paid ? 'Thank you for your order!' : 'Confirming your payment…'}
                        </CardTitle>
                        <CardDescription>
                            {paid
                                ? `Order #${order.id} is paid${order.email ? `. A receipt goes to ${order.email}` : ''}.`
                                : 'This only takes a moment. You can keep this page open.'}
                        </CardDescription>
                        <Badge variant={paid ? 'default' : 'secondary'} className="mx-auto">
                            {paid ? 'Paid' : 'Pending'}
                        </Badge>
                    </CardHeader>

                    <CardContent>
                        <ul className="flex flex-col gap-2 text-sm">
                            {items.map((item) => (
                                <li key={item.id} className="flex justify-between gap-4">
                                    <span>
                                        {item.name} <span className="text-muted-foreground">× {item.quantity}</span>
                                    </span>
                                    <span>{formatPrice(item.price * item.quantity)}</span>
                                </li>
                            ))}
                        </ul>
                        <Separator className="my-4" />
                        <OrderCharges order={order} />
                        <div className="flex justify-between font-medium">
                            <span>Total</span>
                            <span>{formatPrice(order.total)}</span>
                        </div>
                        {order.shipping_address && (
                            <div className="mt-4 flex flex-col gap-1 text-sm text-muted-foreground">
                                <span className="font-medium text-foreground">Shipping to</span>
                                <ShippingAddress address={order.shipping_address} />
                            </div>
                        )}
                    </CardContent>

                    <CardFooter className="justify-center">
                        <Link href="/products" className={buttonVariants({ variant: 'outline' })}>
                            Keep shopping
                        </Link>
                    </CardFooter>
                </Card>
            </section>
        </SiteLayout>
    );
}
