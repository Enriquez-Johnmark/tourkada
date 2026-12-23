import type { PaymentProvider } from '@/types';

export const providerNames: Record<PaymentProvider, string> = {
    paymongo: 'PayMongo',
    maya: 'Maya',
    xendit: 'Xendit',
    practice: 'Practice',
};
