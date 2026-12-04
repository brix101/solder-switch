import { ProductForm } from '@/components/admin/product-form';
import { AdminLayout } from '@/layouts/admin-layout';
import type { Product } from '@/types';

export default function EditProduct({ product }: { product: Product }) {
    return (
        <AdminLayout
            title={`Edit ${product.name}`}
            breadcrumbs={[{ title: 'Products', href: '/admin/products' }, { title: product.name }]}
        >
            <ProductForm product={product} />
        </AdminLayout>
    );
}
