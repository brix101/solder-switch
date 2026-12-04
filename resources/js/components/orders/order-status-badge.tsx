import { Badge } from '@/components/ui/badge';
import type { OrderStatus } from '@/types';

const labels: Record<OrderStatus, string> = {
    pending: 'Awaiting payment',
    paid: 'Paid',
    shipped: 'Shipped',
    delivered: 'Delivered',
    cancelled: 'Cancelled',
};

const variants: Record<OrderStatus, React.ComponentProps<typeof Badge>['variant']> = {
    pending: 'outline',
    paid: 'default',
    shipped: 'secondary',
    delivered: 'secondary',
    cancelled: 'destructive',
};

export function OrderStatusBadge({ status }: { status: OrderStatus }) {
    return <Badge variant={variants[status]}>{labels[status]}</Badge>;
}

export function orderStatusLabel(status: OrderStatus): string {
    return labels[status];
}
