import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AccountLayout } from '@/layouts/account-layout';

export default function VerifyEmail({ email }: { email: string }) {
    return (
        <AccountLayout title="Verify your email">
            <Card>
                <CardHeader>
                    <CardTitle>Check your inbox</CardTitle>
                    <CardDescription>
                        Open the link we sent to {email}. It works for 60 minutes, while you&apos;re logged in.
                    </CardDescription>
                </CardHeader>
                <CardContent className="text-sm text-muted-foreground">
                    Wrong address? Change it in Settings and we&apos;ll send a new link there.
                </CardContent>
            </Card>
        </AccountLayout>
    );
}
