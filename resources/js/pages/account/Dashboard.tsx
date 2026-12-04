import { Link, usePage } from '@inertiajs/react';
import { ChevronRightIcon, PackageIcon, ReceiptIcon, ShieldIcon } from 'lucide-react';

import { OrderStatusBadge } from '@/components/orders/order-status-badge';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { AccountLayout } from '@/layouts/account-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import type { Order, SharedProps } from '@/types';

interface Props {
    recentOrders: Order[];
    orderCount: number;
    /** Paid or shipped: on their way to the customer. */
    toArrive: number;
    memberSince: string;
}

export default function AccountDashboard({ recentOrders, orderCount, toArrive, memberSince }: Props) {
    const { user } = usePage<SharedProps>().props;

    return (
        <AccountLayout title={`Hello, ${user?.name ?? 'there'}`}>
            <div className="grid gap-4 sm:grid-cols-3">
                <Stat label="Orders" value={orderCount} icon={ReceiptIcon} />
                <Stat label="On the way" value={toArrive} icon={PackageIcon} />
                <Card size="sm">
                    <CardHeader>
                        <CardDescription>Member since</CardDescription>
                        <CardTitle className="text-xl">{formatDate(memberSince)}</CardTitle>
                    </CardHeader>
                </Card>
            </div>

            <Card>
                <CardHeader>
                    <CardTitle>Recent orders</CardTitle>
                    <CardDescription>Your last three orders.</CardDescription>
                </CardHeader>
                <CardContent>
                    {recentOrders.length === 0 ? (
                        <div className="flex flex-col items-center gap-3 py-6 text-center text-muted-foreground">
                            <p>You haven't ordered anything yet.</p>
                            <Link href="/products" className={buttonVariants({ variant: 'outline' })}>
                                Browse keyboards
                            </Link>
                        </div>
                    ) : (
                        <ul className="divide-y">
                            {recentOrders.map((order) => (
                                <li key={order.id}>
                                    <Link
                                        href={`/orders/${order.id}`}
                                        className="-mx-2 flex items-center gap-4 rounded-md px-2 py-3 hover:bg-muted/50"
                                    >
                                        <span className="flex-1">
                                            <span className="font-medium">Order #{order.id}</span>
                                            <span className="ml-2 text-sm text-muted-foreground">
                                                {formatDate(order.created_at)}
                                            </span>
                                        </span>
                                        <OrderStatusBadge status={order.status} />
                                        <span className="w-20 text-right tabular-nums">{formatPrice(order.total)}</span>
                                        <ChevronRightIcon className="size-4 text-muted-foreground" aria-hidden="true" />
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                </CardContent>
                {orderCount > recentOrders.length && (
                    <CardFooter>
                        <Link href="/orders" className={buttonVariants({ variant: 'outline', size: 'sm' })}>
                            All {orderCount} orders
                        </Link>
                    </CardFooter>
                )}
            </Card>

            {user?.isAdmin && (
                <Link href="/admin" className={buttonVariants({ variant: 'secondary' })}>
                    <ShieldIcon data-icon="inline-start" />
                    Go to the admin
                </Link>
            )}
        </AccountLayout>
    );
}

function Stat({ label, value, icon: Icon }: { label: string; value: number; icon: typeof ReceiptIcon }) {
    return (
        <Card size="sm">
            <CardHeader>
                <CardDescription className="flex items-center justify-between">
                    {label}
                    <Icon className="size-4" aria-hidden="true" />
                </CardDescription>
                <CardTitle className="text-3xl tabular-nums">{value}</CardTitle>
            </CardHeader>
        </Card>
    );
}
