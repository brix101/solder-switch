import { Link } from '@inertiajs/react';

import { ProductImage } from '@/components/product-image';
import { StockBadge } from '@/components/stock-badge';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import type { Product } from '@/types';

interface Props {
    products: Product[];
}

export default function ProductsIndex({ products }: Props) {
    return (
        <SiteLayout title="Shop">
            <section className="mx-auto max-w-6xl px-6 py-16">
                <div className="flex max-w-2xl flex-col gap-3">
                    <h1 className="text-3xl font-semibold tracking-tight">Shop</h1>
                    <p className="text-muted-foreground">Handmade keyboards, built in small batches.</p>
                </div>

                {products.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed p-10 text-center text-muted-foreground">
                        No keyboards for sale right now. Check back soon.
                    </p>
                ) : (
                    <ul className="mt-10 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                        {products.map((product) => (
                            <li key={product.id}>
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
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </SiteLayout>
    );
}
