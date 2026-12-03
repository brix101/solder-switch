import { SignUpForm } from '@/components/form/sign-up-form';
import { AuthLayout } from '@/layouts/auth-layout';

export default function SignUp() {
    return (
        <AuthLayout title="Sign up">
            <SignUpForm />
        </AuthLayout>
    );
}
