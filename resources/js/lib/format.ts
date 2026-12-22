import type { Role } from '@/types';

const pesos = new Intl.NumberFormat('en-PH', { style: 'currency', currency: 'PHP' });

const philippineTime = new Intl.DateTimeFormat('en-PH', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Manila',
});

export const roleNames: Record<Role, string> = {
    platform_admin: 'Tourkada team',
    admin: 'Admin',
    manager: 'Manager',
    field_staff: 'Field staff',
};

export function formatPesos(centavos: number): string {
    return pesos.format(centavos / 100);
}

const philippineDate = new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeZone: 'Asia/Manila' });

export function formatDate(timestamp: string): string {
    return philippineDate.format(new Date(timestamp));
}

export function formatDateTime(timestamp: string): string {
    return philippineTime.format(new Date(timestamp));
}

/** Read an amount such as "2,500.50" as whole centavos, or null when it isn't one. */
export function parsePesos(text: string): number | null {
    const match = /^(\d+)(?:\.(\d{0,2}))?$/.exec(text.replace(/[,\s₱]/g, ''));

    return match ? Number(match[1]) * 100 + Number((match[2] ?? '').padEnd(2, '0')) : null;
}
