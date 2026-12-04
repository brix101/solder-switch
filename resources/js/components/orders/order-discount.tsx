import { formatPrice } from '@/lib/money';
import type { Order } from '@/types';

/** The "Discount (CODE)" line above an order's total. Nothing when the order had no code. */
export function OrderDiscount({ order }: { order: Order }) {
    if (order.discount <= 0) {
        return null;
    }

    return (
        <div className="flex justify-between text-muted-foreground">
            <span>Discount{order.discount_code && ` (${order.discount_code})`}</span>
            <span className="tabular-nums">−{formatPrice(order.discount)}</span>
        </div>
    );
}
