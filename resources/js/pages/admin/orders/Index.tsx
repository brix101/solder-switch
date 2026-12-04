import { Link } from '@inertiajs/react';
import { ChevronRightIcon, ReceiptIcon } from 'lucide-react';

import { OrderStatusBadge, orderStatusLabel } from '@/components/orders/order-status-badge';
import { Badge } from '@/components/ui/badge';
import { Card } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import { cn } from '@/lib/utils';
import type { Order, OrderStatus } from '@/types';

interface Props {
    orders: Order[];
    /** The status being filtered on, or null for every order. */
    status: OrderStatus | null;
    counts: Record<OrderStatus, number>;
}

const filters: OrderStatus[] = ['paid', 'shipped', 'delivered', 'pending', 'cancelled'];

export default function AdminOrders({ orders, status, counts }: Props) {
    return (
        <AdminLayout title="Orders" breadcrumbs={[{ title: 'Orders' }]}>
            <nav className="flex flex-wrap gap-2" aria-label="Filter by status">
                <FilterLink href="/admin/orders" active={status === null}>
                    All
                </FilterLink>
                {filters.map((filter) => (
                    <FilterLink key={filter} href={`/admin/orders?status=${filter}`} active={status === filter}>
                        {orderStatusLabel(filter)}
                        <Badge variant="outline" className="tabular-nums">
                            {counts[filter]}
                        </Badge>
                    </FilterLink>
                ))}
            </nav>

            {orders.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 p-10 text-center">
                    <ReceiptIcon className="size-8 text-muted-foreground" aria-hidden="true" />
                    <p className="font-medium">No orders here</p>
                </Card>
            ) : (
                <Card className="py-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Order</TableHead>
                                <TableHead>Placed</TableHead>
                                <TableHead>Customer</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="text-right">Total</TableHead>
                                <TableHead>
                                    <span className="sr-only">Open</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {orders.map((order) => (
                                <TableRow key={order.id}>
                                    <TableCell className="font-medium">
                                        <Link href={`/admin/orders/${order.id}`} className="hover:underline">
                                            #{order.id}
                                        </Link>
                                    </TableCell>
                                    <TableCell>{formatDate(order.created_at)}</TableCell>
                                    <TableCell className="text-muted-foreground">{order.email ?? '—'}</TableCell>
                                    <TableCell>
                                        <OrderStatusBadge status={order.status} />
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {formatPrice(order.total)}
                                    </TableCell>
                                    <TableCell className="text-right">
                                        <Link
                                            href={`/admin/orders/${order.id}`}
                                            aria-label={`Open order #${order.id}`}
                                            className="inline-flex text-muted-foreground hover:text-foreground"
                                        >
                                            <ChevronRightIcon className="size-4" />
                                        </Link>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </Card>
            )}
        </AdminLayout>
    );
}

function FilterLink({ href, active, children }: { href: string; active: boolean; children: React.ReactNode }) {
    return (
        <Link
            href={href}
            aria-current={active ? 'page' : undefined}
            className={cn(
                'inline-flex items-center gap-2 rounded-full border px-3 py-1 text-sm transition-colors hover:bg-muted',
                active && 'border-primary bg-primary text-primary-foreground hover:bg-primary/90',
            )}
        >
            {children}
        </Link>
    );
}
