import { router } from '@inertiajs/react';
import { type ComponentProps, useState } from 'react';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';

interface Props {
    label: string;
    title: string;
    description: string;
    href: string;
    method?: 'post' | 'delete';
    data?: Record<string, boolean | number | string>;
    variant?: ComponentProps<typeof Button>['variant'];
}

export function ConfirmButton({ label, title, description, href, method = 'post', data, variant = 'outline' }: Props) {
    const [processing, setProcessing] = useState(false);

    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button type="button" variant={variant} disabled={processing}>
                    {label}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{title}</AlertDialogTitle>
                    <AlertDialogDescription>{description}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant={variant === 'destructive' ? 'destructive' : 'default'}
                        onClick={() =>
                            router.visit(href, {
                                method,
                                data,
                                preserveScroll: true,
                                onStart: () => setProcessing(true),
                                onFinish: () => setProcessing(false),
                            })
                        }
                    >
                        {label}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
