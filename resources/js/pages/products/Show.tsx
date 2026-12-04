import { Link } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';

import { ProductImage } from '@/components/product-image';
import { StockBadge } from '@/components/stock-badge';
import { Button } from '@/components/ui/button';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import type { Product } from '@/types';

interface Props {
    product: Product;
}

export default function ProductShow({ product }: Props) {
    return (
        <SiteLayout title={product.name}>
            <section className="mx-auto max-w-6xl px-6 py-12">
                <Link
                    href="/products"
                    className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground"
                >
                    <ArrowLeftIcon className="size-4" aria-hidden="true" />
                    All keyboards
                </Link>

                <div className="mt-8 grid gap-10 md:grid-cols-2">
                    <ProductImage name={product.name} src={product.photo_url} />

                    <div className="flex flex-col items-start gap-5">
                        <StockBadge stock={product.stock} />
                        <h1 className="text-3xl font-semibold tracking-tight">{product.name}</h1>
                        <p className="text-2xl">{formatPrice(product.price)}</p>
                        <p className="text-pretty text-muted-foreground">{product.description}</p>

                        {/* TODO(cart): wire this up in Stage 2. */}
                        <Button size="lg" disabled title="Coming in Stage 2">
                            {product.stock === 0 ? 'Out of stock' : 'Add to cart'}
                        </Button>
                    </div>
                </div>
            </section>
        </SiteLayout>
    );
}
