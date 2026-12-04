import { Form, usePage } from '@inertiajs/react';

import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { AccountLayout } from '@/layouts/account-layout';
import type { SharedProps } from '@/types';

export default function AccountSettings() {
    return (
        <AccountLayout title="Settings">
            <ProfileForm />
            <PasswordForm />
        </AccountLayout>
    );
}

function ProfileForm() {
    const { user } = usePage<SharedProps>().props;

    return (
        <Card>
            <CardHeader>
                <CardTitle>Profile</CardTitle>
                <CardDescription>Your name and the email you log in with.</CardDescription>
            </CardHeader>
            <CardContent>
                <Form action="/account/profile" method="put" options={{ preserveScroll: true }}>
                    {({ errors, processing }) => (
                        <FieldGroup className="max-w-md">
                            <Field data-invalid={errors.name ? true : undefined}>
                                <FieldLabel htmlFor="name">Name</FieldLabel>
                                <Input
                                    id="name"
                                    name="name"
                                    autoComplete="name"
                                    defaultValue={user?.name}
                                    required
                                    aria-invalid={errors.name ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.name }]} />
                            </Field>

                            <Field data-invalid={errors.email ? true : undefined}>
                                <FieldLabel htmlFor="email">Email</FieldLabel>
                                <Input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autoComplete="email"
                                    defaultValue={user?.email}
                                    required
                                    aria-invalid={errors.email ? true : undefined}
                                />
                                {errors.email ? (
                                    <FieldError errors={[{ message: errors.email }]} />
                                ) : (
                                    <FieldDescription>
                                        Order emails go to the address you enter at checkout.
                                    </FieldDescription>
                                )}
                            </Field>

                            <Field orientation="horizontal">
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    Save profile
                                </Button>
                            </Field>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}

function PasswordForm() {
    return (
        <Card>
            <CardHeader>
                <CardTitle>Password</CardTitle>
                <CardDescription>Changing it signs you out on your other devices.</CardDescription>
            </CardHeader>
            <CardContent>
                <Form
                    action="/account/password"
                    method="put"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    resetOnError
                >
                    {({ errors, processing }) => (
                        <FieldGroup className="max-w-md">
                            <Field data-invalid={errors.current_password ? true : undefined}>
                                <FieldLabel htmlFor="current_password">Current password</FieldLabel>
                                <PasswordInput
                                    id="current_password"
                                    name="current_password"
                                    autoComplete="current-password"
                                    required
                                    aria-invalid={errors.current_password ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.current_password }]} />
                            </Field>

                            <Field data-invalid={errors.password ? true : undefined}>
                                <FieldLabel htmlFor="password">New password</FieldLabel>
                                <PasswordInput
                                    id="password"
                                    name="password"
                                    autoComplete="new-password"
                                    minLength={8}
                                    required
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

                            <Field orientation="horizontal">
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    Change password
                                </Button>
                            </Field>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}
