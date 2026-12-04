import { formatPrice } from '@/lib/money';
import type { Order } from '@/types';

/** The discount and shipping lines above an order's total. */
export function OrderCharges({ order }: { order: Order }) {
    return (
        <>
            {order.discount > 0 && (
                <div className="flex justify-between text-muted-foreground">
                    <span>Discount{order.discount_code && ` (${order.discount_code})`}</span>
                    <span className="tabular-nums">−{formatPrice(order.discount)}</span>
                </div>
            )}
            <div className="flex justify-between text-muted-foreground">
                <span>Shipping</span>
                <span className="tabular-nums">
                    {order.shipping_fee > 0 ? formatPrice(order.shipping_fee) : 'Free'}
                </span>
            </div>
        </>
    );
}
