import { Badge } from '@/components/ui/badge';

/** "In stock", "Only N left" or "Out of stock", from a product's stock count. */
export function StockBadge({ stock }: { stock: number }) {
    if (stock === 0) {
        return <Badge variant="outline">Out of stock</Badge>;
    }

    if (stock <= 3) {
        return <Badge variant="secondary">Only {stock} left</Badge>;
    }

    return <Badge variant="secondary">In stock</Badge>;
}
