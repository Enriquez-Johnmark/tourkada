export type Role = 'admin' | 'manager' | 'field_staff';

export interface Auth {
    user: { id: number; name: string; email: string; role: Role };
    can: { manage_staff: boolean; view_audit_log: boolean; manage_packages: boolean };
}

export interface SharedProps {
    [key: string]: unknown;
    app_name: string;
    status: string | null;
    auth: Auth | null;
}

export interface StaffMember {
    id: number;
    name: string;
    email: string;
    role: Role;
    email_verified_at: string | null;
    suspended_at: string | null;
}

export type PackageStatus = 'draft' | 'published' | 'archived';
export type DownpaymentType = 'percent' | 'fixed' | 'full';

export interface TourPackage {
    id: number;
    title: string;
    slug: string;
    status: PackageStatus;
    summary: string | null;
    itinerary: { title: string; description: string | null }[];
    inclusions: string[];
    exclusions: string[];
    check_in_info: string | null;
    briefing_info: string | null;
    meeting_point: string | null;
    departure_time: string | null;
    arrival_time: string | null;
    base_price_centavos: number;
    extra_rates: { name: string; price_centavos: number }[];
    downpayment_type: DownpaymentType;
    downpayment_percent: number | null;
    downpayment_centavos: number | null;
    non_refundable_centavos: number;
    min_pax: number;
    max_pax: number;
    booking_cutoff_hours: number;
    decision_days: number;
    seo_title: string | null;
    seo_description: string | null;
}

export interface Paginated<T> {
    data: T[];
    total: number;
    current_page: number;
    last_page: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
