import { Form, usePage } from '@inertiajs/react';
import { MailIcon } from 'lucide-react';

import { Alert, AlertAction, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import type { SharedProps } from '@/types';

/** Shown on account pages until the customer verifies their email, with a button to send a new link. */
export function VerifyEmailAlert() {
    const { user } = usePage<SharedProps>().props;

    if (!user || user.emailVerified) {
        return null;
    }

    return (
        <Alert>
            <MailIcon />
            <AlertTitle>Verify your email</AlertTitle>
            <AlertDescription>
                We sent a link to {user.email}. Verifying it also adds any orders you placed with it as a guest.
            </AlertDescription>
            <AlertAction>
                <Form action="/verify-email" method="post" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <Button type="submit" size="sm" variant="outline" disabled={processing}>
                            {processing && <Spinner />}
                            Send a new link
                        </Button>
                    )}
                </Form>
            </AlertAction>
        </Alert>
    );
}
