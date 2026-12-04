import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { ProductImage } from '@/components/product-image';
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

/** Errors for the photo list come back per file, such as `photos.2`; show the first. */
function photoError(errors: Record<string, string>): string | undefined {
    return errors.photos ?? Object.entries(errors).find(([key]) => key.startsWith('photos.'))?.[1];
}

export function ProductForm({ product }: ProductFormProps) {
    const [name, setName] = useState(product?.name ?? '');
    const [slug, setSlug] = useState(product?.slug ?? '');
    // A new product's slug follows its name until someone edits the slug by hand.
    const [slugEdited, setSlugEdited] = useState(product !== undefined);
    const [previews, setPreviews] = useState<string[]>([]);

    // Free the previews' memory when they change or the form closes.
    useEffect(
        () => () => {
            for (const preview of previews) URL.revokeObjectURL(preview);
        },
        [previews],
    );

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

                            {/* An existing product's photos are managed in their own card, beside this form. */}
                            {!product && (
                                <Field data-invalid={photoError(errors) ? true : undefined}>
                                    <FieldLabel htmlFor="photos">Photos</FieldLabel>
                                    {previews.length > 0 && (
                                        <ul className="grid grid-cols-4 gap-2">
                                            {previews.map((preview, position) => (
                                                <li key={preview} className="relative">
                                                    <ProductImage
                                                        name={name || 'New product'}
                                                        src={preview}
                                                        className="rounded-lg"
                                                    />
                                                    {position === 0 && (
                                                        <Badge className="absolute top-1.5 left-1.5">Main</Badge>
                                                    )}
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                    <Input
                                        id="photos"
                                        name="photos[]"
                                        type="file"
                                        multiple
                                        accept="image/jpeg,image/png,image/webp,image/gif"
                                        onChange={(event) => {
                                            const files = Array.from(event.target.files ?? []);
                                            setPreviews(files.map((file) => URL.createObjectURL(file)));
                                        }}
                                        aria-invalid={photoError(errors) ? true : undefined}
                                    />
                                    {photoError(errors) ? (
                                        <FieldError errors={[{ message: photoError(errors) }]} />
                                    ) : (
                                        <FieldDescription>
                                            Up to 10 JPEG, PNG, WebP or GIF images, 4 MB each. The first is the main
                                            photo; you can reorder them after saving.
                                        </FieldDescription>
                                    )}
                                </Field>
                            )}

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

                            <Field orientation="horizontal">
                                <Checkbox id="featured" name="featured" defaultChecked={product?.featured ?? false} />
                                <div className="flex flex-col gap-1">
                                    <FieldLabel htmlFor="featured">Featured</FieldLabel>
                                    <FieldDescription>
                                        Show it on the home page and suggest it on other product pages. Only published
                                        products appear.
                                    </FieldDescription>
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
