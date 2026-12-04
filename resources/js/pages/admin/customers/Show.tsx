import { Link, router } from '@inertiajs/react';
import { ShieldCheckIcon, ShieldOffIcon } from 'lucide-react';

import { OrderStatusBadge } from '@/components/orders/order-status-badge';
import { Stars } from '@/components/reviews/stars';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import type { Customer, CustomerReview, Order, Spending } from '@/types';

interface Props {
    customer: Customer;
    spending: Spending;
    /** Every order on the account, newest first. */
    orders: Order[];
    /** Linked sign-in providers, such as "Google". */
    connections: string[];
    reviews: CustomerReview[];
    /** The customer is the admin looking at the page. */
    isMe: boolean;
    /** False for accounts that only sign in with Google. */
    hasPassword: boolean;
}

export default function AdminCustomerShow({
    customer,
    spending,
    orders,
    connections,
    reviews,
    isMe,
    hasPassword,
}: Props) {
    return (
        <AdminLayout
            title={customer.name}
            breadcrumbs={[{ title: 'Customers', href: '/admin/customers' }, { title: customer.name }]}
        >
            <div className="grid gap-4 lg:grid-cols-[1fr_20rem] lg:items-start">
                <div className="flex flex-col gap-4">
                    <Card className="py-0">
                        <CardHeader className="pt-6">
                            <CardTitle>Orders</CardTitle>
                            <CardDescription>
                                {spending.orders} paid {spending.orders === 1 ? 'order' : 'orders'},{' '}
                                {formatPrice(spending.spent)} in total.
                            </CardDescription>
                        </CardHeader>
                        {orders.length === 0 ? (
                            <CardContent className="pb-6 text-sm text-muted-foreground">No orders yet.</CardContent>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Order</TableHead>
                                        <TableHead>Placed</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead className="text-right">Total</TableHead>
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
                                            <TableCell>
                                                <OrderStatusBadge status={order.status} />
                                            </TableCell>
                                            <TableCell className="text-right tabular-nums">
                                                {formatPrice(order.total)}
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Reviews</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4 text-sm">
                            {reviews.length === 0 ? (
                                <p className="text-muted-foreground">No reviews yet.</p>
                            ) : (
                                reviews.map((review) => (
                                    <div key={review.id} className="flex flex-col gap-1">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <Stars rating={review.rating} />
                                            {review.product_slug ? (
                                                <Link
                                                    href={`/products/${review.product_slug}`}
                                                    className="font-medium hover:underline"
                                                >
                                                    {review.product_name}
                                                </Link>
                                            ) : (
                                                <span className="text-muted-foreground">A deleted product</span>
                                            )}
                                            <span className="text-muted-foreground">
                                                {formatDate(review.created_at)}
                                            </span>
                                        </div>
                                        <p className="whitespace-pre-line text-muted-foreground">{review.body}</p>
                                    </div>
                                ))
                            )}
                        </CardContent>
                    </Card>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle className="flex flex-wrap items-center gap-2">
                            {customer.name}
                            {customer.is_admin && <Badge>Admin</Badge>}
                        </CardTitle>
                        <CardDescription className="break-all">{customer.email}</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-4 text-sm">
                        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
                            <dt className="text-muted-foreground">Joined</dt>
                            <dd>{formatDate(customer.created_at)}</dd>
                            <dt className="text-muted-foreground">Email</dt>
                            <dd>{customer.email_verified_at ? 'Verified' : 'Not verified yet'}</dd>
                            <dt className="text-muted-foreground">Signs in with</dt>
                            <dd>{[...(hasPassword ? ['Password'] : []), ...connections].join(', ')}</dd>
                        </dl>
                        <AdminAccessButton customer={customer} isMe={isMe} />
                    </CardContent>
                </Card>
            </div>
        </AdminLayout>
    );
}

function AdminAccessButton({ customer, isMe }: { customer: Customer; isMe: boolean }) {
    if (isMe) {
        return <p className="text-muted-foreground">This is you. Another admin can remove your admin access.</p>;
    }

    const makeAdmin = !customer.is_admin;
    const submit = () =>
        router.put(`/admin/customers/${customer.id}/admin`, { is_admin: makeAdmin }, { preserveScroll: true });

    return (
        <AlertDialog>
            <AlertDialogTrigger render={<Button variant="outline" />}>
                {makeAdmin ? <ShieldCheckIcon data-icon="inline-start" /> : <ShieldOffIcon data-icon="inline-start" />}
                {makeAdmin ? 'Make admin' : 'Remove admin'}
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>
                        {makeAdmin ? `Make ${customer.name} an admin?` : `Remove ${customer.name}'s admin access?`}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {makeAdmin
                            ? 'They will be able to change products, orders, discount codes and customers, including other admins.'
                            : 'They will keep their account and orders, but lose access to the admin.'}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction variant={makeAdmin ? 'default' : 'destructive'} onClick={submit}>
                        {makeAdmin ? 'Make admin' : 'Remove admin'}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
