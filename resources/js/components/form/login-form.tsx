import { Form, Link, usePage } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';

import { GoogleAuthButton } from '@/components/google-auth-button';
import { PasswordInput } from '@/components/password-input';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

export function LoginForm({ className, ...props }: React.ComponentProps<'div'>) {
    const { status } = usePage<SharedProps>().props;

    return (
        <div className={cn('flex flex-col gap-6', className)} {...props}>
            {status && (
                <Alert>
                    <InfoIcon />
                    <AlertDescription>{status}</AlertDescription>
                </Alert>
            )}
            <Card>
                <CardHeader className="text-center">
                    <CardTitle className="text-xl">Welcome back</CardTitle>
                    <CardDescription>Log in to your Solder &amp; Switch account</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/login" method="post" resetOnError={['password']}>
                        {({ errors, processing }) => (
                            <FieldGroup>
                                <Field>
                                    <GoogleAuthButton>Log in with Google</GoogleAuthButton>
                                </Field>

                                <FieldSeparator className="*:data-[slot=field-separator-content]:bg-card">
                                    Or continue with email
                                </FieldSeparator>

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

                                <Field data-invalid={errors.password ? true : undefined}>
                                    <div className="flex items-center">
                                        <FieldLabel htmlFor="password">Password</FieldLabel>
                                        <Link
                                            href="/forgot-password"
                                            className="ml-auto text-sm underline-offset-4 hover:underline"
                                        >
                                            Forgot your password?
                                        </Link>
                                    </div>
                                    <PasswordInput
                                        id="password"
                                        name="password"
                                        autoComplete="current-password"
                                        required
                                        aria-invalid={errors.password ? true : undefined}
                                    />
                                    <FieldError errors={[{ message: errors.password }]} />
                                </Field>

                                <Field orientation="horizontal">
                                    <Checkbox id="remember" name="remember" />
                                    <FieldLabel htmlFor="remember" className="font-normal">
                                        Remember me
                                    </FieldLabel>
                                </Field>

                                <Field>
                                    <Button type="submit" disabled={processing}>
                                        {processing && <Spinner />}
                                        Log in
                                    </Button>
                                    <FieldDescription className="text-center">
                                        Don&apos;t have an account? <Link href="/sign-up">Sign up</Link>
                                    </FieldDescription>
                                </Field>
                            </FieldGroup>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </div>
    );
}
