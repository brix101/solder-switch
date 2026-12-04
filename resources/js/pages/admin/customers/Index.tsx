import { Form, Link } from '@inertiajs/react';
import { ChevronRightIcon, SearchIcon, UsersIcon, XIcon } from 'lucide-react';

import { GoogleIcon } from '@/components/google-auth-button';
import { Badge } from '@/components/ui/badge';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/dates';
import { formatPrice } from '@/lib/money';
import type { CustomerRow } from '@/types';

interface Props {
    customers: CustomerRow[];
    /** The search terms, or `""` for everyone. */
    q: string;
}

export default function AdminCustomers({ customers, q }: Props) {
    return (
        <AdminLayout title="Customers" breadcrumbs={[{ title: 'Customers' }]}>
            <Form action="/admin/customers" method="get" className="flex max-w-xl gap-2" role="search">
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
                        placeholder="Search by name or email"
                        aria-label="Search customers"
                        className="pl-8"
                    />
                </div>
                <Button type="submit" variant="outline">
                    Search
                </Button>
                {q && (
                    <Link href="/admin/customers" className={buttonVariants({ variant: 'ghost' })}>
                        <XIcon data-icon="inline-start" />
                        Clear
                    </Link>
                )}
            </Form>

            {customers.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 p-10 text-center">
                    <UsersIcon className="size-8 text-muted-foreground" aria-hidden="true" />
                    <p className="font-medium">{q ? `No one matches “${q}”` : 'No customers yet'}</p>
                </Card>
            ) : (
                <Card className="py-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Customer</TableHead>
                                <TableHead>Joined</TableHead>
                                <TableHead className="text-right">Orders</TableHead>
                                <TableHead className="text-right">Spent</TableHead>
                                <TableHead>
                                    <span className="sr-only">Open</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {customers.map((customer) => (
                                <TableRow key={customer.id}>
                                    <TableCell>
                                        <div className="flex flex-col gap-1">
                                            <span className="flex flex-wrap items-center gap-2">
                                                <Link
                                                    href={`/admin/customers/${customer.id}`}
                                                    className="font-medium hover:underline"
                                                >
                                                    {customer.name}
                                                </Link>
                                                {customer.is_admin && <Badge>Admin</Badge>}
                                                {customer.google && (
                                                    <Badge variant="outline">
                                                        <GoogleIcon />
                                                        Google
                                                    </Badge>
                                                )}
                                                {!customer.verified && <Badge variant="outline">Unverified</Badge>}
                                            </span>
                                            <span className="text-xs text-muted-foreground">{customer.email}</span>
                                        </div>
                                    </TableCell>
                                    <TableCell>{formatDate(customer.created_at)}</TableCell>
                                    <TableCell className="text-right tabular-nums">{customer.orders}</TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {formatPrice(customer.spent)}
                                    </TableCell>
                                    <TableCell className="text-right">
                                        <Link
                                            href={`/admin/customers/${customer.id}`}
                                            aria-label={`Open ${customer.name}`}
                                            className="inline-flex text-muted-foreground hover:text-foreground"
                                        >
                                            <ChevronRightIcon className="size-4" />
                                        </Link>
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
