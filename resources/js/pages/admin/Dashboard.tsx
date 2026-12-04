import { Link } from '@inertiajs/react';
import { ArrowLeftIcon, PackageIcon, ReceiptIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AuthLayout } from '@/layouts/auth-layout';

interface Props {
    name: string;
}

const sections = [
    { icon: PackageIcon, title: 'Products', description: 'Add and edit keyboards', stage: 'Stage 1' },
    { icon: ReceiptIcon, title: 'Orders', description: 'Track and ship orders', stage: 'Stage 4' },
];

export default function AdminDashboard({ name }: Props) {
    return (
        <AuthLayout title="Admin">
            <Card>
                <CardHeader>
                    <CardTitle>Admin</CardTitle>
                    <CardDescription>Signed in as {name}. Only admins can see this page.</CardDescription>
                </CardHeader>

                <CardContent className="flex flex-col gap-6">
                    <ul className="flex flex-col gap-3">
                        {sections.map((section) => (
                            <li key={section.title} className="flex items-center gap-3 rounded-lg border p-3">
                                <section.icon className="size-4 text-muted-foreground" aria-hidden="true" />
                                <div className="flex flex-col">
                                    <span className="text-sm font-medium">{section.title}</span>
                                    <span className="text-sm text-muted-foreground">{section.description}</span>
                                </div>
                                <Badge variant="outline" className="ml-auto">
                                    {section.stage}
                                </Badge>
                            </li>
                        ))}
                    </ul>

                    <Link href="/dashboard" className={buttonVariants({ variant: 'outline' })}>
                        <ArrowLeftIcon data-icon="inline-start" />
                        Back to your dashboard
                    </Link>
                </CardContent>
            </Card>
        </AuthLayout>
    );
}
