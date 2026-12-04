import { Head, Link, usePage } from '@inertiajs/react';
import { KeyboardIcon } from 'lucide-react';

import { AppearanceToggle } from '@/components/appearance-toggle';
import { CartSheet } from '@/components/cart/cart-sheet';
import { buttonVariants } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import type { SharedProps } from '@/types';

interface SiteLayoutProps {
    title: string;
    children: React.ReactNode;
}

/** The public shop's layout: header, page content and footer. */
export function SiteLayout({ title, children }: SiteLayoutProps) {
    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col bg-background text-foreground">
                <SiteHeader />
                <main className="flex-1">{children}</main>
                <SiteFooter />
            </div>
        </>
    );
}

function SiteHeader() {
    const { loggedIn } = usePage<SharedProps>().props;

    return (
        <header className="sticky top-0 z-10 border-b bg-background/80 backdrop-blur">
            <div className="mx-auto flex h-14 max-w-6xl items-center gap-6 px-6">
                <Link href="/" className="flex items-center gap-2 font-semibold">
                    <KeyboardIcon className="size-5" aria-hidden="true" />
                    Solder &amp; Switch
                </Link>

                <nav className="hidden items-center gap-5 text-sm text-muted-foreground sm:flex">
                    <Link href="/products" className="transition-colors hover:text-foreground">
                        Shop
                    </Link>
                    <Link href="/#process" className="transition-colors hover:text-foreground">
                        How they're made
                    </Link>
                </nav>

                <div className="ml-auto flex items-center gap-2">
                    <AppearanceToggle />
                    <CartSheet />
                    {loggedIn ? (
                        <Link href="/dashboard" className={buttonVariants({ variant: 'outline', size: 'sm' })}>
                            Dashboard
                        </Link>
                    ) : (
                        <Link href="/login" className={buttonVariants({ variant: 'outline', size: 'sm' })}>
                            Log in
                        </Link>
                    )}
                </div>
            </div>
        </header>
    );
}

function SiteFooter() {
    return (
        <footer className="border-t">
            <div className="mx-auto flex max-w-6xl flex-col gap-4 px-6 py-8 text-sm text-muted-foreground sm:flex-row sm:items-center">
                <span className="flex items-center gap-2 font-medium text-foreground">
                    <KeyboardIcon className="size-4" aria-hidden="true" />
                    Solder &amp; Switch
                </span>
                <Separator orientation="vertical" className="hidden h-4 sm:block" />
                <span>Handmade keyboards</span>
                <span className="sm:ml-auto">© {new Date().getFullYear()} Solder &amp; Switch</span>
            </div>
        </footer>
    );
}
