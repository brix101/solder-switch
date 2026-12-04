import { Form, Link, usePage } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';

import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { AuthLayout } from '@/layouts/auth-layout';
import type { SharedProps } from '@/types';

export default function ForgotPassword() {
    const { status } = usePage<SharedProps>().props;

    return (
        <AuthLayout title="Forgot password">
            <div className="flex flex-col gap-6">
                {status && (
                    <Alert>
                        <InfoIcon />
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}
                <Card>
                    <CardHeader className="text-center">
                        <CardTitle className="text-xl">Forgot your password?</CardTitle>
                        <CardDescription>We&apos;ll email you a link to choose a new one.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form action="/forgot-password" method="post" resetOnSuccess>
                            {({ errors, processing }) => (
                                <FieldGroup>
                                    <Field data-invalid={errors.email ? true : undefined}>
                                        <FieldLabel htmlFor="email">Email</FieldLabel>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            autoComplete="email"
                                            placeholder="you@example.com"
                                            required
                                            autoFocus
                                            aria-invalid={errors.email ? true : undefined}
                                        />
                                        <FieldError errors={[{ message: errors.email }]} />
                                    </Field>

                                    <Field>
                                        <Button type="submit" disabled={processing}>
                                            {processing && <Spinner />}
                                            Email me a reset link
                                        </Button>
                                        <FieldDescription className="text-center">
                                            Remembered it? <Link href="/login">Log in</Link>
                                        </FieldDescription>
                                    </Field>
                                </FieldGroup>
                            )}
                        </Form>
                    </CardContent>
                </Card>
            </div>
        </AuthLayout>
    );
}
