import { Form, router } from '@inertiajs/react';
import { ArrowLeftIcon, ArrowRightIcon, StarIcon, Trash2Icon } from 'lucide-react';

import { ProductImage } from '@/components/product-image';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import type { Product, ProductPhoto } from '@/types';

interface PhotoManagerProps {
    product: Product;
    photos: ProductPhoto[];
    maxPhotos: number;
}

/** An existing product's photos: add more, reorder, pick the main one, delete. */
export function PhotoManager({ product, photos, maxPhotos }: PhotoManagerProps) {
    const url = `/admin/products/${product.slug}/photos`;
    const room = maxPhotos - photos.length;

    function saveOrder(ids: number[]) {
        router.put(url, { ids }, { preserveScroll: true });
    }

    function move(from: number, to: number) {
        const ids = photos.map((photo) => photo.id);
        const [moved] = ids.splice(from, 1);
        ids.splice(to, 0, moved);
        saveOrder(ids);
    }

    return (
        <Card className="max-w-2xl">
            <CardHeader>
                <CardTitle>Photos</CardTitle>
                <CardDescription>
                    The main photo shows in the shop and the cart; the rest appear in the product page&apos;s gallery.
                </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-6">
                {photos.length > 0 && (
                    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3">
                        {photos.map((photo, position) => (
                            <li key={photo.id} className="flex flex-col gap-2">
                                <div className="relative">
                                    <ProductImage
                                        name={`${product.name}, photo ${position + 1}`}
                                        src={photo.thumb_url}
                                    />
                                    {position === 0 && <Badge className="absolute top-2 left-2">Main</Badge>}
                                </div>
                                <div className="flex items-center gap-1">
                                    <Button
                                        variant="ghost"
                                        size="icon-sm"
                                        disabled={position === 0}
                                        onClick={() => move(position, position - 1)}
                                        aria-label="Move earlier"
                                    >
                                        <ArrowLeftIcon />
                                    </Button>
                                    <Button
                                        variant="ghost"
                                        size="icon-sm"
                                        disabled={position === photos.length - 1}
                                        onClick={() => move(position, position + 1)}
                                        aria-label="Move later"
                                    >
                                        <ArrowRightIcon />
                                    </Button>
                                    {position > 0 && (
                                        <Button
                                            variant="ghost"
                                            size="icon-sm"
                                            onClick={() => move(position, 0)}
                                            aria-label="Make this the main photo"
                                        >
                                            <StarIcon />
                                        </Button>
                                    )}
                                    <Button
                                        variant="ghost"
                                        size="icon-sm"
                                        className="ml-auto"
                                        onClick={() => {
                                            if (confirm('Delete this photo?')) {
                                                router.delete(`${url}/${photo.id}`, { preserveScroll: true });
                                            }
                                        }}
                                        aria-label="Delete photo"
                                    >
                                        <Trash2Icon />
                                    </Button>
                                </div>
                            </li>
                        ))}
                    </ul>
                )}

                {room > 0 ? (
                    <Form action={url} method="post" options={{ preserveScroll: true }} resetOnSuccess>
                        {({ errors, processing }) => {
                            const error =
                                errors.photos ?? Object.entries(errors).find(([key]) => key.startsWith('photos.'))?.[1];
                            return (
                                <Field data-invalid={error ? true : undefined}>
                                    <div className="flex gap-2">
                                        <Input
                                            name="photos[]"
                                            type="file"
                                            multiple
                                            required
                                            accept="image/jpeg,image/png,image/webp,image/gif"
                                            aria-label="Add photos"
                                            aria-invalid={error ? true : undefined}
                                        />
                                        <Button type="submit" variant="outline" disabled={processing}>
                                            {processing && <Spinner />}
                                            Upload
                                        </Button>
                                    </div>
                                    {error ? (
                                        <FieldError errors={[{ message: error }]} />
                                    ) : (
                                        <FieldDescription>
                                            Room for {room} more. JPEG, PNG, WebP or GIF, up to 4 MB each.
                                        </FieldDescription>
                                    )}
                                </Field>
                            );
                        }}
                    </Form>
                ) : (
                    <p className="text-sm text-muted-foreground">
                        This product has the most photos it can have ({maxPhotos}). Delete one to add another.
                    </p>
                )}
            </CardContent>
        </Card>
    );
}
