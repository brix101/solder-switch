import { Form, router } from '@inertiajs/react';
import { ExternalLinkIcon, TruckIcon } from 'lucide-react';

import { OrderStatusBadge } from '@/components/orders/order-status-badge';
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
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Separator } from '@/components/ui/separator';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import { OrderCharges } from '@/components/orders/order-charges';
import { ShippingAddress } from '@/components/orders/shipping-address';
import type { Order, OrderItem, OrderStatus } from '@/types';

interface Props {
    order: Order;
    items: OrderItem[];
    /** The account's name, for orders placed while logged in. */
    customer: string | null;
}

export default function AdminOrderShow({ order, items, customer }: Props) {
    const url = `/admin/orders/${order.id}`;
    const setStatus = (status: OrderStatus) => router.put(url, { status }, { preserveScroll: true });

    return (
        <AdminLayout
            title={`Order #${order.id}`}
            breadcrumbs={[{ title: 'Orders', href: '/admin/orders' }, { title: `#${order.id}` }]}
        >
            <div className="grid gap-4 lg:grid-cols-[1fr_20rem] lg:items-start">
                <Card>
                    <CardHeader>
                        <CardTitle>Items</CardTitle>
                        <CardDescription>Names and prices as they were at checkout.</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-3 text-sm">
                        {items.map((item) => (
                            <div key={item.id} className="flex justify-between gap-4">
                                <span>
                                    {item.name}{' '}
                                    <span className="text-muted-foreground">
                                        × {item.quantity} at {formatPrice(item.price)}
                                    </span>
                                </span>
                                <span className="tabular-nums">{formatPrice(item.price * item.quantity)}</span>
                            </div>
                        ))}
                        <Separator />
                        <OrderCharges order={order} />
                        <div className="flex justify-between font-medium">
                            <span>Total</span>
                            <span className="tabular-nums">{formatPrice(order.total)}</span>
                        </div>
                    </CardContent>
                </Card>

                <div className="flex flex-col gap-4">
                    <Card>
                        <CardHeader>
                            <CardTitle>Ship to</CardTitle>
                        </CardHeader>
                        <CardContent className="text-sm text-muted-foreground">
                            {order.shipping_address ? (
                                <ShippingAddress address={order.shipping_address} />
                            ) : (
                                <span>No address yet: Stripe sends it when the payment arrives.</span>
                            )}
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <div className="flex items-center justify-between">
                                <CardTitle>Status</CardTitle>
                                <OrderStatusBadge status={order.status} />
                            </div>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-1 text-sm text-muted-foreground">
                            <span>Placed {formatDate(order.created_at)}</span>
                            {order.paid_at && <span>Paid {formatDate(order.paid_at)}</span>}
                            {order.shipped_at && <span>Shipped {formatDate(order.shipped_at)}</span>}
                            {order.tracking_number && (
                                <span className="flex items-center gap-1">
                                    <TruckIcon className="size-4" aria-hidden="true" />
                                    <span className="font-mono text-foreground">{order.tracking_number}</span>
                                </span>
                            )}
                        </CardContent>

                        {order.status === 'pending' && (
                            <CardFooter className="text-sm text-muted-foreground">
                                Waiting for payment. If it never comes, Stripe expires the checkout and the stock goes
                                back on sale.
                            </CardFooter>
                        )}

                        {order.status === 'paid' && (
                            <CardFooter className="flex-col items-stretch gap-3">
                                <Form action={url} method="put" options={{ preserveScroll: true }}>
                                    {({ errors, processing }) => (
                                        <div className="flex flex-col gap-3">
                                            <input type="hidden" name="status" value="shipped" />
                                            <Field data-invalid={Boolean(errors.tracking_number)}>
                                                <FieldLabel htmlFor="tracking_number">Tracking number</FieldLabel>
                                                <Input
                                                    id="tracking_number"
                                                    name="tracking_number"
                                                    aria-invalid={Boolean(errors.tracking_number)}
                                                />
                                                {errors.tracking_number ? (
                                                    <FieldError errors={[{ message: errors.tracking_number }]} />
                                                ) : (
                                                    <FieldDescription>Shown to the customer.</FieldDescription>
                                                )}
                                            </Field>
                                            <Button type="submit" disabled={processing}>
                                                <TruckIcon data-icon="inline-start" />
                                                Mark shipped
                                            </Button>
                                        </div>
                                    )}
                                </Form>
                                <CancelOrder onConfirm={() => setStatus('cancelled')} />
                            </CardFooter>
                        )}

                        {order.status === 'shipped' && (
                            <CardFooter>
                                <Button className="w-full" onClick={() => setStatus('delivered')}>
                                    Mark delivered
                                </Button>
                            </CardFooter>
                        )}
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Emails</CardTitle>
                            <CardDescription>What the customer receives.</CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-2 text-sm">
                            <EmailPreviewLink href={`${url}/emails/confirmation`}>Order confirmation</EmailPreviewLink>
                            {order.tracking_number && (
                                <EmailPreviewLink href={`${url}/emails/shipped`}>
                                    Shipped, with tracking
                                </EmailPreviewLink>
                            )}
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Customer</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-1 text-sm">
                            <span>{customer ?? 'Guest'}</span>
                            <span className="text-muted-foreground">{order.email ?? 'Email arrives with payment'}</span>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </AdminLayout>
    );
}

function CancelOrder({ onConfirm }: { onConfirm: () => void }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger render={<Button variant="outline" className="text-destructive" />}>
                Cancel order
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Cancel this order?</AlertDialogTitle>
                    <AlertDialogDescription>
                        Its keyboards go back on sale. This doesn't refund the customer: do that in Stripe's dashboard.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Keep it</AlertDialogCancel>
                    <AlertDialogAction variant="destructive" onClick={onConfirm}>
                        Cancel order
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

/** Emails are plain HTML pages, not Inertia pages, so these are ordinary links in a new tab. */
function EmailPreviewLink({ href, children }: { href: string; children: React.ReactNode }) {
    return (
        <a href={href} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 hover:underline">
            {children}
            <ExternalLinkIcon className="size-3.5 text-muted-foreground" aria-hidden="true" />
        </a>
    );
}
