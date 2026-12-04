import { Link } from '@inertiajs/react';
import { ArrowLeftIcon, TruckIcon } from 'lucide-react';

import { OrderStatusBadge } from '@/components/orders/order-status-badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { AccountLayout } from '@/layouts/account-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import { OrderCharges } from '@/components/orders/order-charges';
import { ShippingAddress } from '@/components/orders/shipping-address';
import type { Order, OrderItem } from '@/types';

interface Props {
    order: Order;
    items: OrderItem[];
}

export default function OrderShow({ order, items }: Props) {
    return (
        <AccountLayout title={`Order #${order.id}`}>
            <Link
                href="/orders"
                className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground"
            >
                <ArrowLeftIcon className="size-4" aria-hidden="true" />
                Your orders
            </Link>

            <Card>
                <CardHeader>
                    <div className="flex items-center justify-between gap-4">
                        <CardTitle className="text-2xl">Order #{order.id}</CardTitle>
                        <OrderStatusBadge status={order.status} />
                    </div>
                    <CardDescription>Placed {formatDate(order.created_at)}</CardDescription>
                </CardHeader>

                <CardContent className="flex flex-col gap-4">
                    {order.tracking_number && (
                        <div className="flex items-center gap-2 rounded-lg bg-muted p-3 text-sm">
                            <TruckIcon className="size-4" aria-hidden="true" />
                            <span>
                                Shipped{order.shipped_at ? ` ${formatDate(order.shipped_at)}` : ''}. Tracking number{' '}
                                <span className="font-mono">{order.tracking_number}</span>
                            </span>
                        </div>
                    )}

                    <ul className="flex flex-col gap-2 text-sm">
                        {items.map((item) => (
                            <li key={item.id} className="flex justify-between gap-4">
                                <span>
                                    {item.name} <span className="text-muted-foreground">× {item.quantity}</span>
                                </span>
                                <span className="tabular-nums">{formatPrice(item.price * item.quantity)}</span>
                            </li>
                        ))}
                    </ul>
                    <Separator />
                    <OrderCharges order={order} />
                    <div className="flex justify-between font-medium">
                        <span>Total</span>
                        <span className="tabular-nums">{formatPrice(order.total)}</span>
                    </div>
                    {order.shipping_address && (
                        <>
                            <Separator />
                            <div className="flex flex-col gap-1 text-sm text-muted-foreground">
                                <span className="font-medium text-foreground">Shipping to</span>
                                <ShippingAddress address={order.shipping_address} />
                            </div>
                        </>
                    )}
                </CardContent>
            </Card>
        </AccountLayout>
    );
}
