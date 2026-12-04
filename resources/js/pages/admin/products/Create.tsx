import { ProductForm } from '@/components/admin/product-form';
import { AdminLayout } from '@/layouts/admin-layout';

export default function CreateProduct() {
    return (
        <AdminLayout
            title="Add product"
            breadcrumbs={[{ title: 'Products', href: '/admin/products' }, { title: 'Add' }]}
        >
            <ProductForm />
        </AdminLayout>
    );
}
