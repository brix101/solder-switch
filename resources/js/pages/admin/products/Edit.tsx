import { PhotoManager } from '@/components/admin/photo-manager';
import { ProductForm } from '@/components/admin/product-form';
import { AdminLayout } from '@/layouts/admin-layout';
import type { Product, ProductPhoto } from '@/types';

interface EditProductProps {
    product: Product;
    photos: ProductPhoto[];
    maxPhotos: number;
}

export default function EditProduct({ product, photos, maxPhotos }: EditProductProps) {
    return (
        <AdminLayout
            title={`Edit ${product.name}`}
            breadcrumbs={[{ title: 'Products', href: '/admin/products' }, { title: product.name }]}
        >
            <div className="flex flex-col gap-6">
                <ProductForm product={product} />
                <PhotoManager product={product} photos={photos} maxPhotos={maxPhotos} />
            </div>
        </AdminLayout>
    );
}
