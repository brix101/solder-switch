import { LoginForm } from '@/components/form/login-form';
import { AuthLayout } from '@/layouts/auth-layout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <LoginForm />
        </AuthLayout>
    );
}
