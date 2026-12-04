import { Link, usePage } from '@inertiajs/react';
import { CircleAlertIcon, CircleCheckIcon } from 'lucide-react';

import { Alert, AlertDescription } from '@/components/ui/alert';
import { VerifyEmailAlert } from '@/components/verify-email-alert';
import { SiteLayout } from '@/layouts/site-layout';
import { cn } from '@/lib/utils';
import type { FlashData } from '@/types';

const tabs = [
    { title: 'Overview', href: '/dashboard' },
    { title: 'Orders', href: '/orders' },
    { title: 'Settings', href: '/account' },
];

interface AccountLayoutProps {
    title: string;
    children: React.ReactNode;
}

/** The signed-in customer's pages: the shop's header and footer, plus tabs for the account's sections. */
export function AccountLayout({ title, children }: AccountLayoutProps) {
    const { url, flash } = usePage();
    const message = flash as FlashData;

    return (
        <SiteLayout title={title}>
            <section className="mx-auto flex max-w-4xl flex-col gap-6 px-6 py-12">
                <div className="flex flex-col gap-4">
                    <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                    <nav className="flex gap-1 border-b" aria-label="Account">
                        {tabs.map((tab) => {
                            const active = url === tab.href || url.startsWith(`${tab.href}/`);
                            return (
                                <Link
                                    key={tab.href}
                                    href={tab.href}
                                    aria-current={active ? 'page' : undefined}
                                    className={cn(
                                        '-mb-px border-b-2 border-transparent px-3 py-2 text-sm text-muted-foreground transition-colors hover:text-foreground',
                                        active && 'border-primary font-medium text-foreground',
                                    )}
                                >
                                    {tab.title}
                                </Link>
                            );
                        })}
                    </nav>
                </div>

                {typeof message?.success === 'string' && (
                    <Alert>
                        <CircleCheckIcon />
                        <AlertDescription>{message.success}</AlertDescription>
                    </Alert>
                )}
                {typeof message?.error === 'string' && (
                    <Alert variant="destructive">
                        <CircleAlertIcon />
                        <AlertDescription>{message.error}</AlertDescription>
                    </Alert>
                )}
                <VerifyEmailAlert />

                {children}
            </section>
        </SiteLayout>
    );
}
