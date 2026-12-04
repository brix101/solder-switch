import { Link } from '@inertiajs/react';
import { ChevronRightIcon, ReceiptIcon } from 'lucide-react';

import { OrderStatusBadge } from '@/components/orders/order-status-badge';
import { buttonVariants } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import type { Order } from '@/types';

export default function OrdersIndex({ orders }: { orders: Order[] }) {
    return (
        <SiteLayout title="Your orders">
            <section className="mx-auto max-w-3xl px-6 py-12">
                <h1 className="text-3xl font-semibold tracking-tight">Your orders</h1>

                {orders.length === 0 ? (
                    <div className="mt-10 flex flex-col items-center gap-4 rounded-xl border border-dashed p-12 text-center text-muted-foreground">
                        <ReceiptIcon className="size-10 opacity-40" aria-hidden="true" />
                        <p>No orders yet.</p>
                        <Link href="/products" className={buttonVariants({ variant: 'outline' })}>
                            Browse keyboards
                        </Link>
                    </div>
                ) : (
                    <ul className="mt-8 divide-y rounded-xl border">
                        {orders.map((order) => (
                            <li key={order.id}>
                                <Link
                                    href={`/orders/${order.id}`}
                                    className="flex items-center gap-4 p-4 transition-colors hover:bg-muted/50"
                                >
                                    <div className="flex flex-1 flex-col gap-1">
                                        <span className="font-medium">Order #{order.id}</span>
                                        <span className="text-sm text-muted-foreground">
                                            {formatDate(order.created_at)}
                                        </span>
                                    </div>
                                    <OrderStatusBadge status={order.status} />
                                    <span className="w-24 text-right font-medium tabular-nums">
                                        {formatPrice(order.total)}
                                    </span>
                                    <ChevronRightIcon className="size-4 text-muted-foreground" aria-hidden="true" />
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </SiteLayout>
    );
}
