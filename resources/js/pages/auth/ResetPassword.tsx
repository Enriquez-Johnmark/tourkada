import { NewPasswordForm } from '@/components/new-password-form';
import { AuthLayout } from '@/layouts/auth-layout';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    return (
        <AuthLayout title="Choose a new password" description="You'll be signed out on every device.">
            <NewPasswordForm action="/reset-password" email={email} token={token} submitLabel="Save password" />
        </AuthLayout>
    );
}
