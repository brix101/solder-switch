import { Form, Link } from '@inertiajs/react';

import { GoogleAuthButton } from '@/components/google-auth-button';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { cn } from '@/lib/utils';

export function SignUpForm({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div className={cn('flex flex-col gap-6', className)} {...props}>
            <Card>
                <CardHeader className="text-center">
                    <CardTitle className="text-xl">Create your account</CardTitle>
                    <CardDescription>Track your orders and check out faster</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/sign-up" method="post" resetOnError={['password', 'password_confirmation']}>
                        {({ errors, processing }) => (
                            <FieldGroup>
                                <Field>
                                    <GoogleAuthButton>Sign up with Google</GoogleAuthButton>
                                </Field>

                                <FieldSeparator className="*:data-[slot=field-separator-content]:bg-card">
                                    Or sign up with email
                                </FieldSeparator>

                                <Field data-invalid={errors.name ? true : undefined}>
                                    <FieldLabel htmlFor="name">Name</FieldLabel>
                                    <Input
                                        id="name"
                                        name="name"
                                        autoComplete="name"
                                        required
                                        autoFocus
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
                                        placeholder="you@example.com"
                                        required
                                        aria-invalid={errors.email ? true : undefined}
                                    />
                                    <FieldError errors={[{ message: errors.email }]} />
                                </Field>

                                <Field data-invalid={errors.password ? true : undefined}>
                                    <FieldLabel htmlFor="password">Password</FieldLabel>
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
                                    <FieldLabel htmlFor="password_confirmation">Confirm password</FieldLabel>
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
                                        Create account
                                    </Button>
                                    <FieldDescription className="text-center">
                                        Already have an account? <Link href="/login">Log in</Link>
                                    </FieldDescription>
                                </Field>
                            </FieldGroup>
                        )}
                    </Form>
                </CardContent>
            </Card>

            <FieldDescription className="px-6 text-center">
                By creating an account, you agree to our <Link href="/terms">Terms of Service</Link> and{' '}
                <Link href="/privacy">Privacy Policy</Link>.
            </FieldDescription>
        </div>
    );
}
