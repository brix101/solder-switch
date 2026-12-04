import { Form, usePage } from '@inertiajs/react';

import { GoogleIcon } from '@/components/google-auth-button';
import { PasswordInput } from '@/components/password-input';
import { Badge } from '@/components/ui/badge';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { AccountLayout } from '@/layouts/account-layout';
import type { Connection, SharedProps } from '@/types';

interface SettingsProps {
    hasPassword: boolean;
    connections: Connection[];
}

export default function AccountSettings({ hasPassword, connections }: SettingsProps) {
    return (
        <AccountLayout title="Settings">
            <ProfileForm />
            <ConnectedAccounts connections={connections} hasPassword={hasPassword} />
            <PasswordForm hasPassword={hasPassword} />
        </AccountLayout>
    );
}

function ConnectedAccounts({ connections, hasPassword }: SettingsProps) {
    const connectedCount = connections.filter((connection) => connection.connected).length;
    // Without a password, the last connected account is the only way to log in.
    const onlyWayIn = !hasPassword && connectedCount <= 1;

    return (
        <Card>
            <CardHeader>
                <CardTitle>Connected accounts</CardTitle>
                <CardDescription>Log in with any account connected here.</CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col divide-y">
                {connections.map((connection) => (
                    <div
                        key={connection.provider}
                        className="flex flex-wrap items-center justify-between gap-3 py-3 first:pt-0 last:pb-0"
                    >
                        <div className="flex items-center gap-3">
                            <span className="flex size-9 items-center justify-center rounded-md border [&_svg]:size-5">
                                {connection.provider === 'google' && <GoogleIcon />}
                            </span>
                            <span className="font-medium">{connection.name}</span>
                            {connection.connected ? (
                                <Badge>Connected</Badge>
                            ) : (
                                <Badge variant="outline">Not connected</Badge>
                            )}
                        </div>

                        {connection.connected ? (
                            <Form
                                action={`/account/connections/${connection.provider}`}
                                method="delete"
                                options={{ preserveScroll: true }}
                                className="flex flex-col items-end gap-1"
                            >
                                {({ processing }) => (
                                    <>
                                        <Button type="submit" variant="outline" disabled={onlyWayIn || processing}>
                                            {processing && <Spinner />}
                                            Disconnect
                                        </Button>
                                        {onlyWayIn && (
                                            <p className="text-sm text-muted-foreground">
                                                Set a password first, so you can still log in.
                                            </p>
                                        )}
                                    </>
                                )}
                            </Form>
                        ) : (
                            <a
                                href={`/auth/${connection.provider}/redirect`}
                                className={buttonVariants({ variant: 'outline' })}
                            >
                                Connect
                            </a>
                        )}
                    </div>
                ))}
            </CardContent>
        </Card>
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

function PasswordForm({ hasPassword }: { hasPassword: boolean }) {
    return (
        <Card>
            <CardHeader>
                <CardTitle>{hasPassword ? 'Password' : 'Set a password'}</CardTitle>
                <CardDescription>
                    {hasPassword
                        ? 'Changing it signs you out on your other devices.'
                        : 'You log in with Google. Add a password to also log in with your email.'}
                </CardDescription>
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
                            {hasPassword && (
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
                            )}

                            <Field data-invalid={errors.password ? true : undefined}>
                                <FieldLabel htmlFor="password">{hasPassword ? 'New password' : 'Password'}</FieldLabel>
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
                                <FieldLabel htmlFor="password_confirmation">
                                    {hasPassword ? 'Confirm new password' : 'Confirm password'}
                                </FieldLabel>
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
                                    {hasPassword ? 'Change password' : 'Set password'}
                                </Button>
                            </Field>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}
