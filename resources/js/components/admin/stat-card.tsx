import type { LucideIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Card, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';

interface StatCardProps {
    label: string;
    icon: LucideIcon;
    /** Leave out for a stat that isn't built yet. */
    value?: string | number;
    hint?: string;
}

/** One number on the admin dashboard. */
export function StatCard({ label, icon: Icon, value, hint }: StatCardProps) {
    return (
        <Card>
            <CardHeader>
                <CardDescription className="flex items-center justify-between">
                    {label}
                    <Icon className="size-4" aria-hidden="true" />
                </CardDescription>
                <CardTitle className="text-3xl tabular-nums">
                    {value ?? <span className="text-muted-foreground">—</span>}
                </CardTitle>
            </CardHeader>
            <CardFooter className="text-sm text-muted-foreground">
                {value === undefined ? <Badge variant="outline">Coming soon</Badge> : hint}
            </CardFooter>
        </Card>
    );
}
