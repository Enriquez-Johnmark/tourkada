import { AuthLayout } from '@/layouts/auth-layout';

export default function Paused({ name }: { name: string }) {
    return (
        <AuthLayout title="This site is paused" description={`The site for ${name} isn't available right now.`}>
            <p>If you work here, ask your Admin to contact Tourkada. Nothing has been deleted.</p>
        </AuthLayout>
    );
}
