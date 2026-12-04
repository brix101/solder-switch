import { Link } from '@inertiajs/react';

import { ProductImage } from '@/components/product-image';
import { StockBadge } from '@/components/stock-badge';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { formatPrice } from '@/lib/money';
import type { Product } from '@/types';

export function ProductCard({ product }: { product: Product }) {
    return (
        <Link href={`/products/${product.slug}`} className="group block h-full">
            <Card className="h-full transition-shadow group-hover:shadow-md">
                <CardContent>
                    <ProductImage name={product.name} src={product.photo_url} />
                </CardContent>
                <CardHeader>
                    <CardTitle className="group-hover:underline">{product.name}</CardTitle>
                </CardHeader>
                <CardFooter className="mt-auto justify-between">
                    <span className="font-medium">{formatPrice(product.price)}</span>
                    <StockBadge stock={product.stock} />
                </CardFooter>
            </Card>
        </Link>
    );
}
