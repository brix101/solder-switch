import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import type { Product } from '@/types';

interface ProductFormProps {
    /** Leave out to add a new product. */
    product?: Product;
}

/** `"Corne V4 (Hotswap)"` → `"corne-v4-hotswap"`. The server checks the result too. */
function slugify(text: string): string {
    return text
        .normalize('NFKD')
        .replace(/[̀-ͯ]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

export function ProductForm({ product }: ProductFormProps) {
    const [name, setName] = useState(product?.name ?? '');
    const [slug, setSlug] = useState(product?.slug ?? '');
    // A new product's slug follows its name until someone edits the slug by hand.
    const [slugEdited, setSlugEdited] = useState(product !== undefined);

    return (
        <Card className="max-w-2xl">
            <CardContent>
                <Form
                    action={product ? `/admin/products/${product.slug}` : '/admin/products'}
                    method={product ? 'put' : 'post'}
                    // Admins type dollars; the server stores whole cents.
                    transform={(data) => ({ ...data, price: Math.round(Number(data.price) * 100) })}
                >
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <Field data-invalid={errors.name ? true : undefined}>
                                <FieldLabel htmlFor="name">Name</FieldLabel>
                                <Input
                                    id="name"
                                    name="name"
                                    value={name}
                                    onChange={(event) => {
                                        setName(event.target.value);
                                        if (!slugEdited) {
                                            setSlug(slugify(event.target.value));
                                        }
                                    }}
                                    required
                                    autoFocus
                                    aria-invalid={errors.name ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.name }]} />
                            </Field>

                            <Field data-invalid={errors.slug ? true : undefined}>
                                <FieldLabel htmlFor="slug">Slug</FieldLabel>
                                <Input
                                    id="slug"
                                    name="slug"
                                    value={slug}
                                    onChange={(event) => {
                                        setSlug(event.target.value);
                                        setSlugEdited(true);
                                    }}
                                    required
                                    aria-invalid={errors.slug ? true : undefined}
                                />
                                {errors.slug ? (
                                    <FieldError errors={[{ message: errors.slug }]} />
                                ) : (
                                    <FieldDescription>
                                        The web address: /products/{slug || 'your-keyboard'}
                                    </FieldDescription>
                                )}
                            </Field>

                            <Field data-invalid={errors.description ? true : undefined}>
                                <FieldLabel htmlFor="description">Description</FieldLabel>
                                <Textarea
                                    id="description"
                                    name="description"
                                    defaultValue={product?.description}
                                    rows={5}
                                    required
                                    aria-invalid={errors.description ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.description }]} />
                            </Field>

                            <div className="grid gap-6 sm:grid-cols-2">
                                <Field data-invalid={errors.price ? true : undefined}>
                                    <FieldLabel htmlFor="price">Price (USD)</FieldLabel>
                                    <Input
                                        id="price"
                                        name="price"
                                        type="number"
                                        inputMode="decimal"
                                        min="0.01"
                                        step="0.01"
                                        defaultValue={product ? (product.price / 100).toFixed(2) : undefined}
                                        required
                                        aria-invalid={errors.price ? true : undefined}
                                    />
                                    <FieldError errors={[{ message: errors.price }]} />
                                </Field>

                                <Field data-invalid={errors.stock ? true : undefined}>
                                    <FieldLabel htmlFor="stock">Stock</FieldLabel>
                                    <Input
                                        id="stock"
                                        name="stock"
                                        type="number"
                                        inputMode="numeric"
                                        min="0"
                                        step="1"
                                        defaultValue={product?.stock ?? 0}
                                        required
                                        aria-invalid={errors.stock ? true : undefined}
                                    />
                                    <FieldError errors={[{ message: errors.stock }]} />
                                </Field>
                            </div>

                            <Field orientation="horizontal">
                                <Checkbox
                                    id="published"
                                    name="published"
                                    defaultChecked={product?.published ?? false}
                                />
                                <div className="flex flex-col gap-1">
                                    <FieldLabel htmlFor="published">Published</FieldLabel>
                                    <FieldDescription>Show this product in the shop.</FieldDescription>
                                </div>
                            </Field>

                            <div className="flex gap-2">
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    {product ? 'Save changes' : 'Add product'}
                                </Button>
                                <Link href="/admin/products" className={buttonVariants({ variant: 'outline' })}>
                                    Cancel
                                </Link>
                            </div>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}
