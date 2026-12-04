import { Form, Link } from '@inertiajs/react';
import { SearchIcon, XIcon } from 'lucide-react';

import { ProductImage } from '@/components/product-image';
import { StockBadge } from '@/components/stock-badge';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import type { Product } from '@/types';

interface Props {
    products: Product[];
    /** The search terms, or `""` when showing the whole shop. */
    q: string;
}

export default function ProductsIndex({ products, q }: Props) {
    return (
        <SiteLayout title="Shop">
            <section className="mx-auto max-w-6xl px-6 py-16">
                <div className="flex max-w-2xl flex-col gap-3">
                    <h1 className="text-3xl font-semibold tracking-tight">Shop</h1>
                    <p className="text-muted-foreground">Handmade keyboards, built in small batches.</p>
                </div>

                <Form action="/products" method="get" className="mt-8 flex max-w-xl gap-2" role="search">
                    <div className="relative flex-1">
                        <SearchIcon
                            className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground"
                            aria-hidden="true"
                        />
                        <Input
                            key={q}
                            name="q"
                            type="search"
                            defaultValue={q}
                            placeholder="Search keyboards: split, silent, wireless…"
                            aria-label="Search keyboards"
                            className="pl-8"
                        />
                    </div>
                    <Button type="submit" variant="outline">
                        Search
                    </Button>
                </Form>

                {q && (
                    <p className="mt-4 flex items-center gap-2 text-sm text-muted-foreground">
                        {products.length} {products.length === 1 ? 'keyboard matches' : 'keyboards match'} “{q}”
                        <Link href="/products" className={buttonVariants({ variant: 'ghost', size: 'sm' })}>
                            <XIcon data-icon="inline-start" />
                            Clear
                        </Link>
                    </p>
                )}

                {products.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed p-10 text-center text-muted-foreground">
                        {q
                            ? 'No keyboards match that. Try other words, such as the layout or switch type.'
                            : 'No keyboards for sale right now. Check back soon.'}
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
