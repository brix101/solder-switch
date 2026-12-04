import { Link, router } from '@inertiajs/react';
import { PackageIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react';

import { ProductImage } from '@/components/product-image';
import { StockBadge } from '@/components/stock-badge';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatPrice } from '@/lib/money';
import type { Product } from '@/types';

export default function AdminProducts({ products }: { products: Product[] }) {
    return (
        <AdminLayout
            title="Products"
            breadcrumbs={[{ title: 'Products' }]}
            actions={
                <Link href="/admin/products/create" className={buttonVariants()}>
                    <PlusIcon data-icon="inline-start" />
                    Add product
                </Link>
            }
        >
            {products.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 p-10 text-center">
                    <PackageIcon className="size-8 text-muted-foreground" aria-hidden="true" />
                    <p className="font-medium">No products yet</p>
                    <p className="text-sm text-muted-foreground">Add your first keyboard to start selling.</p>
                </Card>
            ) : (
                <Card className="py-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="text-right">Price</TableHead>
                                <TableHead>Stock</TableHead>
                                <TableHead className="text-right">
                                    <span className="sr-only">Actions</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {products.map((product) => (
                                <TableRow key={product.id}>
                                    <TableCell>
                                        <div className="flex items-center gap-3">
                                            <ProductImage
                                                name={product.name}
                                                src={product.photo_url}
                                                className="w-14 shrink-0 rounded-md"
                                            />
                                            <div className="flex flex-col">
                                                <span className="font-medium">{product.name}</span>
                                                <span className="text-xs text-muted-foreground">/{product.slug}</span>
                                            </div>
                                        </div>
                                    </TableCell>
                                    <TableCell>
                                        <div className="flex flex-wrap gap-1">
                                            {product.published ? (
                                                <Badge>Published</Badge>
                                            ) : (
                                                <Badge variant="outline">Hidden</Badge>
                                            )}
                                            {product.featured && <Badge variant="secondary">Featured</Badge>}
                                        </div>
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {formatPrice(product.price)}
                                    </TableCell>
                                    <TableCell>
                                        <span className="flex items-center gap-2">
                                            <span className="tabular-nums">{product.stock}</span>
                                            <StockBadge stock={product.stock} />
                                        </span>
                                    </TableCell>
                                    <TableCell>
                                        <div className="flex justify-end gap-1">
                                            <Link
                                                href={`/admin/products/${product.slug}/edit`}
                                                className={buttonVariants({ variant: 'ghost', size: 'icon-sm' })}
                                                aria-label={`Edit ${product.name}`}
                                            >
                                                <PencilIcon />
                                            </Link>
                                            <DeleteProductButton product={product} />
                                        </div>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </Card>
            )}
        </AdminLayout>
    );
}

function DeleteProductButton({ product }: { product: Product }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger
                render={<Button variant="ghost" size="icon-sm" aria-label={`Delete ${product.name}`} />}
            >
                <Trash2Icon />
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete {product.name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        It will be removed from the shop and can't be brought back. To hide it for now, untick Published
                        instead.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => router.delete(`/admin/products/${product.slug}`)}
                    >
                        Delete
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
