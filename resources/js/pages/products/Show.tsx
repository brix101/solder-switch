import { Form, Link } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';

import { ProductCard } from '@/components/product-card';
import { ProductGallery } from '@/components/product-gallery';
import { ReviewSection } from '@/components/reviews/review-section';
import { Stars } from '@/components/reviews/stars';
import { StockBadge } from '@/components/stock-badge';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SiteLayout } from '@/layouts/site-layout';
import { formatPrice } from '@/lib/money';
import type { Product, ProductPhoto, RatingSummary, Review } from '@/types';

interface Props {
    product: Product;
    photos: ProductPhoto[];
    /** Other keyboards to suggest: bought together, then featured, then newest. */
    related: Product[];
    reviews: Review[];
    rating: RatingSummary;
    myReview: { rating: number; body: string } | null;
    canReview: boolean;
}

export default function ProductShow({ product, photos, related, reviews, rating, myReview, canReview }: Props) {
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
                    <ProductGallery name={product.name} photos={photos} />

                    <div className="flex flex-col items-start gap-5">
                        <StockBadge stock={product.stock} />
                        <h1 className="text-3xl font-semibold tracking-tight">{product.name}</h1>
                        <p className="text-2xl">{formatPrice(product.price)}</p>
                        {rating.average !== null && (
                            <a
                                href="#reviews"
                                className="flex items-center gap-2 text-sm text-muted-foreground hover:text-foreground"
                            >
                                <Stars rating={rating.average} />
                                {rating.average.toFixed(1)} ({rating.count})
                            </a>
                        )}
                        <p className="text-pretty text-muted-foreground">{product.description}</p>

                        {product.stock === 0 ? (
                            <Button size="lg" disabled>
                                Out of stock
                            </Button>
                        ) : (
                            <Form
                                action={`/cart/items/${product.slug}`}
                                method="post"
                                options={{ preserveScroll: true }}
                                className="flex w-full flex-col gap-2"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <div className="flex items-end gap-3">
                                            <Field className="w-24">
                                                <FieldLabel htmlFor="quantity">Quantity</FieldLabel>
                                                <Input
                                                    id="quantity"
                                                    name="quantity"
                                                    type="number"
                                                    min={1}
                                                    max={product.stock}
                                                    defaultValue={1}
                                                    aria-invalid={Boolean(errors.quantity)}
                                                />
                                            </Field>
                                            <Button type="submit" size="lg" disabled={processing}>
                                                Add to cart
                                            </Button>
                                        </div>
                                        {errors.quantity && <FieldError errors={[{ message: errors.quantity }]} />}
                                    </>
                                )}
                            </Form>
                        )}
                    </div>
                </div>

                <ReviewSection
                    slug={product.slug}
                    reviews={reviews}
                    rating={rating}
                    myReview={myReview}
                    canReview={canReview}
                />

                {related.length > 0 && (
                    <section className="mt-16 flex flex-col gap-6" aria-labelledby="related">
                        <h2 id="related" className="text-2xl font-semibold tracking-tight">
                            You might also like
                        </h2>
                        <ul className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
                            {related.map((other) => (
                                <li key={other.id}>
                                    <ProductCard product={other} />
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </section>
        </SiteLayout>
    );
}
