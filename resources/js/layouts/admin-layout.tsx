import { Form, Head, Link, usePage } from '@inertiajs/react';
import {
    CircleAlertIcon,
    CircleCheckIcon,
    KeyboardIcon,
    LayoutDashboardIcon,
    LogOutIcon,
    PackageIcon,
    ReceiptIcon,
    StoreIcon,
    TicketPercentIcon,
    UsersIcon,
    type LucideIcon,
} from 'lucide-react';
import { Fragment } from 'react';

import { AppearanceToggle } from '@/components/appearance-toggle';
import { Alert, AlertDescription } from '@/components/ui/alert';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Separator } from '@/components/ui/separator';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarRail,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import type { FlashData, SharedProps } from '@/types';

interface NavItem {
    title: string;
    href: string;
    icon: LucideIcon;
    /** Shown as a "Soon" badge and not clickable yet. */
    comingSoon?: boolean;
}

/** The admin menu. To add a section, add a line here and a route under `/admin` in `src/routes/web.rs`. */
const navigation: { label: string; items: NavItem[] }[] = [
    {
        label: 'Overview',
        items: [{ title: 'Dashboard', href: '/admin', icon: LayoutDashboardIcon }],
    },
    {
        label: 'Store',
        items: [
            { title: 'Products', href: '/admin/products', icon: PackageIcon },
            { title: 'Orders', href: '/admin/orders', icon: ReceiptIcon },
            { title: 'Discount codes', href: '/admin/discount-codes', icon: TicketPercentIcon },
            { title: 'Customers', href: '/admin/customers', icon: UsersIcon, comingSoon: true },
        ],
    },
];

export interface Crumb {
    title: string;
    href?: string;
}

interface AdminLayoutProps {
    title: string;
    /** The trail shown in the top bar, such as Products › Edit. */
    breadcrumbs?: Crumb[];
    /** Buttons shown on the right of the page heading. */
    actions?: React.ReactNode;
    children: React.ReactNode;
}

export function AdminLayout({ title, breadcrumbs = [], actions, children }: AdminLayoutProps) {
    return (
        <TooltipProvider>
            <Head title={`${title} · Admin`} />

            <SidebarProvider>
                <AdminSidebar />

                <SidebarInset>
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <Separator orientation="vertical" className="mr-2 h-4" />
                        <AdminBreadcrumbs items={[{ title: 'Admin', href: '/admin' }, ...breadcrumbs]} />
                        <div className="ml-auto">
                            <AppearanceToggle />
                        </div>
                    </header>

                    <div className="flex flex-1 flex-col gap-6 p-4 md:p-6">
                        <FlashMessage />

                        <div className="flex flex-wrap items-center justify-between gap-4">
                            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                            {actions && <div className="flex items-center gap-2">{actions}</div>}
                        </div>

                        {children}
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </TooltipProvider>
    );
}

function AdminSidebar() {
    const { url, props } = usePage<SharedProps>();

    // "/admin" is active only on the dashboard itself; other items also match their sub-pages.
    const isActive = (href: string) => (href === '/admin' ? url === href : url.startsWith(href));

    return (
        <Sidebar collapsible="icon">
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" render={<Link href="/admin" />}>
                            <span className="flex size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                                <KeyboardIcon className="size-4" />
                            </span>
                            <span className="flex flex-col leading-tight">
                                <span className="font-semibold">Solder &amp; Switch</span>
                                <span className="text-xs text-muted-foreground">Admin</span>
                            </span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarHeader>

            <SidebarContent>
                {navigation.map((group) => (
                    <SidebarGroup key={group.label}>
                        <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
                        <SidebarGroupContent>
                            <SidebarMenu>
                                {group.items.map((item) => (
                                    <SidebarMenuItem key={item.href}>
                                        {item.comingSoon ? (
                                            <SidebarMenuButton disabled tooltip={`${item.title} (coming soon)`}>
                                                <item.icon />
                                                <span>{item.title}</span>
                                            </SidebarMenuButton>
                                        ) : (
                                            <SidebarMenuButton
                                                isActive={isActive(item.href)}
                                                tooltip={item.title}
                                                render={<Link href={item.href} />}
                                            >
                                                <item.icon />
                                                <span>{item.title}</span>
                                            </SidebarMenuButton>
                                        )}
                                        {item.comingSoon && <SidebarMenuBadge>Soon</SidebarMenuBadge>}
                                    </SidebarMenuItem>
                                ))}
                            </SidebarMenu>
                        </SidebarGroupContent>
                    </SidebarGroup>
                ))}
            </SidebarContent>

            <SidebarFooter>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton tooltip="View the shop" render={<Link href="/" />}>
                            <StoreIcon />
                            <span>View the shop</span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem>
                        <Form action="/logout" method="post">
                            <SidebarMenuButton type="submit" tooltip="Log out">
                                <LogOutIcon />
                                <span className="flex flex-col items-start leading-tight">
                                    <span>Log out</span>
                                    {props.user && (
                                        <span className="text-xs text-muted-foreground">{props.user.email}</span>
                                    )}
                                </span>
                            </SidebarMenuButton>
                        </Form>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarFooter>

            <SidebarRail />
        </Sidebar>
    );
}

function AdminBreadcrumbs({ items }: { items: Crumb[] }) {
    return (
        <Breadcrumb>
            <BreadcrumbList>
                {items.map((item, index) => {
                    const isLast = index === items.length - 1;

                    return (
                        <Fragment key={`${item.title}-${index}`}>
                            {index > 0 && <BreadcrumbSeparator />}
                            <BreadcrumbItem>
                                {isLast || !item.href ? (
                                    <BreadcrumbPage>{item.title}</BreadcrumbPage>
                                ) : (
                                    <BreadcrumbLink render={<Link href={item.href} />}>{item.title}</BreadcrumbLink>
                                )}
                            </BreadcrumbItem>
                        </Fragment>
                    );
                })}
            </BreadcrumbList>
        </Breadcrumb>
    );
}

function FlashMessage() {
    const flash = usePage().flash as FlashData;

    if (typeof flash?.error === 'string') {
        return (
            <Alert variant="destructive">
                <CircleAlertIcon />
                <AlertDescription>{flash.error}</AlertDescription>
            </Alert>
        );
    }

    if (typeof flash?.success !== 'string') {
        return null;
    }

    return (
        <Alert>
            <CircleCheckIcon />
            <AlertDescription>{flash.success}</AlertDescription>
        </Alert>
    );
}
