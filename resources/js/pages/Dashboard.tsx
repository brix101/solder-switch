import { Form, Link } from '@inertiajs/react';
import { ArrowLeftIcon, ReceiptIcon, ShieldIcon } from 'lucide-react';

import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AuthLayout } from '@/layouts/auth-layout';

interface Props {
    name: string;
    email: string;
    canViewAdmin: boolean;
}

export default function Dashboard({ name, email, canViewAdmin }: Props) {
    return (
        <AuthLayout title="Dashboard">
            <Card>
                <CardHeader>
                    <CardTitle>Hello, {name}</CardTitle>
                    <CardDescription>This page is only visible when you're logged in.</CardDescription>
                </CardHeader>

                <CardContent className="flex flex-col gap-6">
                    <p className="text-sm text-muted-foreground">Signed in as {email}</p>

                    <div className="flex flex-col gap-2">
                        {canViewAdmin && (
                            <Link href="/admin" className={buttonVariants()}>
                                <ShieldIcon data-icon="inline-start" />
                                Admin
                            </Link>
                        )}

                        <Link href="/orders" className={buttonVariants({ variant: 'secondary' })}>
                            <ReceiptIcon data-icon="inline-start" />
                            Your orders
                        </Link>

                        <Link href="/" className={buttonVariants({ variant: 'secondary' })}>
                            <ArrowLeftIcon data-icon="inline-start" />
                            Back to the shop
                        </Link>

                        <Form action="/logout" method="post">
                            {({ processing }) => (
                                <Button type="submit" variant="outline" disabled={processing} className="w-full">
                                    Log out
                                </Button>
                            )}
                        </Form>
                    </div>
                </CardContent>
            </Card>
        </AuthLayout>
    );
}
