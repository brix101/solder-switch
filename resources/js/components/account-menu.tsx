import { Link, router, usePage } from '@inertiajs/react';
import { LayoutDashboardIcon, LogOutIcon, ReceiptIcon, SettingsIcon, ShieldIcon } from 'lucide-react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { SharedProps } from '@/types';

function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0]?.toUpperCase())
        .join('');
}

/** The signed-in customer's menu in the shop header. */
export function AccountMenu() {
    const { user } = usePage<SharedProps>().props;
    if (!user) {
        return null;
    }

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={<Button variant="ghost" size="icon" className="rounded-full" aria-label="Your account" />}
            >
                <Avatar className="size-8">
                    <AvatarFallback className="text-xs">{initials(user.name)}</AvatarFallback>
                </Avatar>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-56">
                <DropdownMenuGroup>
                    <DropdownMenuLabel className="flex flex-col">
                        <span className="truncate text-sm font-medium text-foreground">{user.name}</span>
                        <span className="truncate text-xs font-normal">{user.email}</span>
                    </DropdownMenuLabel>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem render={<Link href="/dashboard" />}>
                        <LayoutDashboardIcon />
                        Overview
                    </DropdownMenuItem>
                    <DropdownMenuItem render={<Link href="/orders" />}>
                        <ReceiptIcon />
                        Orders
                    </DropdownMenuItem>
                    <DropdownMenuItem render={<Link href="/account" />}>
                        <SettingsIcon />
                        Settings
                    </DropdownMenuItem>
                    {user.isAdmin && (
                        <DropdownMenuItem render={<Link href="/admin" />}>
                            <ShieldIcon />
                            Admin
                        </DropdownMenuItem>
                    )}
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem onClick={() => router.post('/logout')}>
                    <LogOutIcon />
                    Log out
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
