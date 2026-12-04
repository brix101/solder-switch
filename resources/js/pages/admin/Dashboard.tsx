import { Link } from '@inertiajs/react';
import { DollarSignIcon, EyeIcon, PackageIcon, PackageXIcon, PlusIcon, ReceiptIcon } from 'lucide-react';

import { StatCard } from '@/components/admin/stat-card';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatPrice } from '@/lib/money';

interface Props {
    stats: {
        products: number;
        published: number;
        outOfStock: number;
        toShip: number;
        /** In cents: paid, shipped and delivered orders. */
        revenue: number;
    };
}

export default function AdminDashboard({ stats }: Props) {
    return (
        <AdminLayout
            title="Dashboard"
            actions={
                <Link href="/admin/products/create" className={buttonVariants()}>
                    <PlusIcon data-icon="inline-start" />
                    Add product
                </Link>
            }
        >
            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                <StatCard label="Products" icon={PackageIcon} value={stats.products} hint="All products, hidden too" />
                <StatCard label="In the shop" icon={EyeIcon} value={stats.published} hint="Published and visible" />
                <StatCard
                    label="Out of stock"
                    icon={PackageXIcon}
                    value={stats.outOfStock}
                    hint="Published, but none left"
                />
                <StatCard label="To ship" icon={ReceiptIcon} value={stats.toShip} hint="Paid, waiting to be shipped" />
                <StatCard
                    label="Revenue"
                    icon={DollarSignIcon}
                    value={formatPrice(stats.revenue)}
                    hint="Paid, shipped and delivered"
                />
            </div>

            <Card>
                <CardHeader>
                    <CardTitle>Getting started</CardTitle>
                    <CardDescription>What you can manage here today.</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-wrap gap-2">
                    <Link href="/admin/orders?status=paid" className={buttonVariants({ variant: 'outline' })}>
                        Orders to ship
                    </Link>
                    <Link href="/admin/products" className={buttonVariants({ variant: 'outline' })}>
                        Manage products
                    </Link>
                    <Link href="/products" className={buttonVariants({ variant: 'outline' })}>
                        See the shop as a customer
                    </Link>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
