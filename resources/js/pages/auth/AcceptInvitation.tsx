import { NewPasswordForm } from '@/components/new-password-form';
import { AuthLayout } from '@/layouts/auth-layout';

export default function AcceptInvitation({ name, email, action }: { name: string; email: string; action: string }) {
    return (
        <AuthLayout title={`Welcome, ${name}`} description="Choose a password to start using the staff portal.">
            <NewPasswordForm action={action} email={email} submitLabel="Save and sign in" />
        </AuthLayout>
    );
}
