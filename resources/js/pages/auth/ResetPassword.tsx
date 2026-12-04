import { Form } from '@inertiajs/react';

import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { AuthLayout } from '@/layouts/auth-layout';

interface ResetPasswordProps {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: ResetPasswordProps) {
    return (
        <AuthLayout title="Reset password">
            <Card>
                <CardHeader className="text-center">
                    <CardTitle className="text-xl">Choose a new password</CardTitle>
                    <CardDescription>You&apos;ll be logged out on your other devices.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/reset-password" method="post" resetOnError={['password', 'password_confirmation']}>
                        {({ errors, processing }) => (
                            <FieldGroup>
                                <input type="hidden" name="token" value={token} />

                                <Field data-invalid={errors.email ? true : undefined}>
                                    <FieldLabel htmlFor="email">Email</FieldLabel>
                                    {/* Read-only, so a password manager saves the new password for this account. */}
                                    <Input
                                        id="email"
                                        name="email"
                                        type="email"
                                        autoComplete="username"
                                        value={email}
                                        readOnly
                                        aria-invalid={errors.email ? true : undefined}
                                    />
                                    <FieldError errors={[{ message: errors.email }]} />
                                </Field>

                                <Field data-invalid={errors.password ? true : undefined}>
                                    <FieldLabel htmlFor="password">New password</FieldLabel>
                                    <PasswordInput
                                        id="password"
                                        name="password"
                                        autoComplete="new-password"
                                        minLength={8}
                                        required
                                        autoFocus
                                        aria-invalid={errors.password ? true : undefined}
                                    />
                                    {errors.password ? (
                                        <FieldError errors={[{ message: errors.password }]} />
                                    ) : (
                                        <FieldDescription>At least 8 characters.</FieldDescription>
                                    )}
                                </Field>

                                <Field>
                                    <FieldLabel htmlFor="password_confirmation">Confirm new password</FieldLabel>
                                    <PasswordInput
                                        id="password_confirmation"
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                        required
                                    />
                                </Field>

                                <Field>
                                    <Button type="submit" disabled={processing}>
                                        {processing && <Spinner />}
                                        Reset password
                                    </Button>
                                </Field>
                            </FieldGroup>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </AuthLayout>
    );
}
