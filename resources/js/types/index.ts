import type { ActivityLevel } from '@/lib/activity';
import type { ThemeName } from '@/lib/themes';

export type Role = 'platform_admin' | 'admin' | 'manager' | 'field_staff' | 'agent' | 'support';

export interface Auth {
    user: { id: number; name: string; email: string; role: Role };
    can: {
        manage_staff: boolean;
        manage_company: boolean;
        manage_companies: boolean;
        view_audit_log: boolean;
        manage_packages: boolean;
        book_as_agent: boolean;
    };
    /** The company rents out vans with a driver, and this person looks after them. */
    rents_vans: boolean;
    /** Whether the company sells gift vouchers, or ever did. */
    has_vouchers: boolean;
    needs_setup: boolean;
    /** Customers who wait for an answer. */
    messages_waiting: number;
    /** Payments that somebody has to check. */
    payments_waiting: number;
    /** Bookings that still need an invoice. Nothing while the company keeps none here. */
    invoices_waiting: number | null;
}

export interface SharedProps {
    [key: string]: unknown;
    site: {
        name: string;
        brand_color: string | null;
        /** The look of the booking site. */
        theme: ThemeName;
        logo: string | null;
        is_platform: boolean;
        /** How customers reach the company. The Tourkada team's own site has none. */
        contact: {
            email: string | null;
            phone: string | null;
            address: string | null;
            dot_accreditation: string | null;
        } | null;
        /** The pages that have something to read. */
        has: {
            posts: boolean;
            reviews: boolean;
            about: boolean;
            impact: boolean;
            questions: boolean;
            private_trips: boolean;
            news: boolean;
            /** Whether guests can see how to pay. */
            payments: boolean;
            /** Whether there is more than one place to choose from, for a company that wants such a menu. */
            destinations: boolean;
            /** Whether guests can book a whole boat. */
            boats: boolean;
            /** Whether someone can buy a gift voucher here, or has one to use. */
            gift_vouchers: boolean;
            /** Whether the company shows its registration with the tax office. */
            registration: boolean;
            /** Whether guests can book a van with its driver. */
            rides: boolean;
            /** Whether some trips follow a clock of another country. */
            trips_abroad: boolean;
        };
        /** Whether someone at the company has Messages open, so a question gets an answer at once. */
        is_answering: boolean;
    };
    status: string | null;
    auth: Auth | null;
    /** Set while Tourkada may open this company's account, for people who can see its bookings. */
    support: { until: string; visitors: string[] } | null;
    /** The help topic about this page, for whoever is signed in. */
    help: string | null;
    /** What the Tourkada team tells everyone who signs in. */
    notices: Notice[];
}

/** The number of an invoice that the company made elsewhere. */
export interface Invoice {
    id: number;
    number: string;
    issued_on: string;
    amount_centavos: number;
    added_by: string;
}

/** Something to read in `/help`. */
export interface HelpTopic {
    slug: string;
    title: string;
}

export interface Notice {
    id: number;
    body: string;
    shows_until: string;
}

export interface Message {
    id: number;
    kind: 'customer' | 'answer' | 'note';
    body: string;
    created_at: string;
}

export type CompanyStatus = 'active' | 'suspended' | 'closed';

/** Cancelling this many days before the trip, or more, costs this share of the price. */
export interface FeeStep {
    days_before: number;
    percent: number;
}

export interface Company {
    id: number;
    name: string;
    slug: string;
    status: CompanyStatus;
    contact_email: string | null;
    contact_phone: string | null;
    address: string | null;
    dot_accreditation: string | null;
    brand_color: string | null;
    logo: string | null;
    email_sender_name: string | null;
    booking_terms: string | null;
    cancellation_policy: string | null;
    waiver: string | null;
    cancellation_fees: FeeStep[];
    takes_online_bookings: boolean;
    asks_for_reviews: boolean;
    takes_private_trips: boolean;
    sends_news: boolean;
    guest_details_months: number | null;
    created_at: string;
}

export interface StaffMember {
    id: number;
    name: string;
    email: string;
    role: Role;
    email_verified_at: string | null;
    suspended_at: string | null;
    two_step_confirmed_at: string | null;
}

export type PackageStatus = 'draft' | 'published' | 'archived';
export type DownpaymentType = 'percent' | 'fixed' | 'full';

export type Meal = 'breakfast' | 'lunch' | 'dinner';

/** A place on the map. */
export interface Stop {
    name: string;
    latitude: number;
    longitude: number;
}

export interface ItineraryDay {
    title: string;
    description: string | null;
    stops: Stop[];
    meals: Meal[];
    /** Where guests sleep that night. */
    stay: string | null;
}

export interface TourPackage {
    id: number;
    title: string;
    slug: string;
    status: PackageStatus;
    summary: string | null;
    place: string | null;
    /** Two letters, such as PH. */
    country: string;
    /** Whose clock it follows, such as Asia/Manila. */
    time_zone: string;
    kinds: string[];
    activity_level: ActivityLevel | null;
    highlights: string[];
    good_for: string[];
    not_for: string[];
    videos: VideoLink[];
    itinerary: ItineraryDay[];
    inclusions: string[];
    exclusions: string[];
    needs_waiver: boolean;
    check_in_info: string | null;
    briefing_info: string | null;
    meeting_point: string | null;
    pickup_places: PickupPlace[];
    departure_time: string | null;
    arrival_time: string | null;
    after_trip_message: string | null;
    base_price_centavos: number;
    extra_rates: { name: string; price_centavos: number }[];
    extras: Extra[];
    local_fees: LocalFee[];
    downpayment_type: DownpaymentType;
    downpayment_percent: number | null;
    downpayment_centavos: number | null;
    non_refundable_centavos: number;
    cancellation_fees: FeeStep[] | null;
    min_pax: number;
    max_pax: number;
    booking_cutoff_hours: number;
    booking_opens_days: number | null;
    expected_when: string | null;
    decision_days: number;
    seo_title: string | null;
    seo_description: string | null;
}

/** A picture and the copies kept of it. See `lib/pictures.ts`. */
export interface Photo {
    /** The start of its file names. */
    name: string;
    width: number;
    height: number;
    description: string;
}

/** A video on YouTube or Vimeo, as the company typed it. */
export interface VideoLink {
    title: string;
    url: string;
}

/** A video of a trip, for the page of the trip. */
export interface Video {
    title: string;
    site: string;
    /** The address of the player. */
    src: string;
}

export interface PackagePhoto extends Photo {
    id: number;
}

/** A blog post as the staff who write it see it. */
export interface Post {
    id: number;
    title: string;
    slug: string;
    summary: string | null;
    body: string | null;
    category: string | null;
    tags: string[];
    cover: Photo | null;
    /** Null for a draft, and in the future for a scheduled post. */
    published_at: string | null;
}

/** What guests think of a trip, or of the whole company. */
export interface Score {
    average: number;
    count: number;
}

export type HiddenBecause = 'offensive' | 'private_details' | 'other_subject' | 'guest_asked';

/** A review as visitors see it. */
export interface PublicReview {
    id: number;
    rating: number;
    author: string;
    body: string | null;
    reply: string | null;
    /** The first day of the month. */
    travelled_in: string;
    trip: { title: string; slug: string | null };
}

export interface Question {
    question: string;
    /** Markdown. */
    answer: string;
}

export interface PostSummary {
    slug: string;
    title: string;
    summary: string | null;
    category: string | null;
    cover: Photo | null;
    published_at: string;
}

export type DepartureStatus = 'draft' | 'scheduled' | 'confirmed' | 'completed' | 'cancelled' | 'moved';

export interface Departure {
    id: number;
    tour_package_id: number;
    departure_schedule_id: number | null;
    status: DepartureStatus;
    departs_on: string;
    departure_time: string;
    time_zone: string;
    min_pax: number;
    capacity: number;
    decision_on: string;
    /** Set when this date doesn't use the package's price. */
    own_price_centavos: number | null;
    /** Only people with its link can see and book it. */
    is_private: boolean;
    cancellation_reason: string | null;
    /** The boat or van that its group has to itself. */
    boat_id: number | null;
    /** From when the van of a ride is needed. Nothing for any other trip. */
    busy_from: string | null;
    /** How many guests the price of the boat covers. */
    included_guests: number | null;
    /** Its guests are being asked to move, so it takes no bookings. */
    is_moving: boolean;
    tour_package: TourPackage;
}

/** Where a van picks its guests up and drops them off. */
export interface RideDetails {
    pickup_address: string | null;
    dropoff_address: string | null;
    flight_number: string | null;
}

/** A ride as guests see it. */
export interface Ride {
    slug: string;
    title: string;
    description: string | null;
    starts_from: string;
    /** Nothing when the van stays with them for some hours. */
    goes_to: string | null;
    minutes: number;
    waiting: string | null;
    included: string[];
    not_included: string[];
    price_centavos: number;
    /** How many guests fit in the largest van. */
    most: number;
    time_zone: string;
}

/** A departure as guests see it. */
export interface TripDate {
    /** Nothing for a free day of a boat, which isn't a departure yet. */
    id: number | null;
    departs_on: string;
    departure_time: string;
    time_zone: string;
}

export type Availability = 'open' | 'full' | 'closed' | 'not_yet' | 'paused' | 'cancelled';

/** A departure on the company's own site. */
export interface SaleDate extends TripDate {
    id: number;
    last_day: string;
    seats_left: number;
    price_centavos: number;
    availability: Availability;
    /** The day from which guests can book, while it is still to come. */
    opens_on: string | null;
}

/** What a customer accepts before booking. */
export interface Terms {
    booking_terms: string | null;
    cancellation_policy: string | null;
    cancellation_fees: FeeStep[];
    non_refundable_centavos: number;
    /** What every guest signs before the trip. */
    waiver?: string | null;
}

export type AnswerKind = 'waiting' | 'accepted' | 'other_date' | 'refund' | 'cancelled' | 'no_answer' | 'withdrawn';

/** What a booking still has to answer after the company changed or called off its trip. */
export interface DateQuestion {
    offer: TripDate | null;
    answer_by: string;
    reason: string;
}

export interface DepartureSchedule {
    id: number;
    tour_package_id: number;
    weekdays: number[];
    starts_on: string;
    ends_on: string;
    departure_time: string;
    time_zone: string;
    min_pax: number;
    capacity: number;
    decision_days: number;
    tour_package: TourPackage;
}

export interface BlackoutDate {
    id: number;
    starts_on: string;
    ends_on: string;
    reason: string;
}

export type BookingSource = 'walk_in' | 'phone' | 'social_media' | 'email' | 'website' | 'agent' | 'imported';
export type SeatState = 'confirmed' | 'held' | 'expired' | 'cancelled';
export type Mark = 'arrived' | 'no_show';

export interface Rate {
    name: string | null;
    price_centavos: number;
}

export interface Booking {
    id: number;
    departure_id: number;
    reference: string;
    source: BookingSource;
    emergency_contact_name: string | null;
    emergency_contact_number: string | null;
    /** What the guests want the company to know. */
    guest_request: string | null;
    pickup_place: string | null;
    /** Only Managers read it. */
    /** The number it had before the company came to Tourkada. */
    old_reference: string | null;
    office_note: string | null;
    rates: Rate[];
    booking_terms: string | null;
    cancellation_policy: string | null;
    cancellation_fees: FeeStep[];
    non_refundable_centavos: number;
    over_capacity_reason: string | null;
    guest_details_deleted_at: string | null;
    code_discount: Discount | null;
    approved_discount: Discount | null;
    created_at: string;
}

/** Road is a van, bus or car. */
export type VehicleKind = 'road' | 'boat';

/** What carries guests. */
export interface Vehicle {
    id: number;
    name: string;
    kind: VehicleKind;
    seats: number;
    retired_at: string | null;
    /** One group can book the whole boat on the company's site. */
    is_offered: boolean;
    description: string | null;
    length: string | null;
    cabins: number | null;
    overnight_guests: number | null;
    videos: VideoLink[];
}

/** What a whole boat costs for one trip. */
export interface BoatPrice {
    price_centavos: number;
    /** How many guests the price covers. */
    included_guests: number;
    extra_guest_centavos: number;
    /** How many guests can come on this trip. */
    most: number;
}

/** A boat in a list on the company's site. */
export interface BoatCard {
    slug: string;
    name: string;
    description: string | null;
    guests: number;
    overnight_guests: number | null;
    photo: PackagePhoto | null;
    price: BoatPrice;
    trips: string[];
}

/** Someone who booked before and books again. */
export interface ReturningCustomer {
    id: number;
    name: string;
    first_name: string | null;
    last_name: string;
    email: string | null;
    contact_number: string | null;
}

/** Where guests wait and when. A place that isn't offered any more has no day and time. */
export interface Pickup {
    place: string;
    day: string | null;
    time: string | null;
}

/** Where a package picks guests up. */
export interface PickupPlace {
    name: string;
    minutes_before: number;
}

/** Something to add to a trip for a price. */
/** What each guest pays to a government or a port. */
export interface LocalFee {
    name: string;
    price_centavos: number;
    paid: 'in_price' | 'on_the_day';
}

export interface Extra {
    name: string;
    price_centavos: number;
    /** One guest, such as a kayak, or everyone on the booking, such as a private boat. */
    per: 'guest' | 'booking';
}

export interface Guest {
    id: number;
    is_lead: boolean;
    first_name: string | null;
    last_name: string | null;
    birthday: string | null;
    address: string | null;
    nationality: string | null;
    email: string | null;
    contact_number: string | null;
    whatsapp_number: string | null;
    rate_name: string | null;
    price_centavos: number;
    /** The larger discount, which comes off the price. */
    discount_centavos: number;
    /** What they added, at the price of the day they did. No discount applies to these. */
    extras: Extra[];
    held_until: string | null;
    confirmed_at: string | null;
    cancelled_at: string | null;
    cancellation_reason: string | null;
    cancellation_fee_centavos: number | null;
    arrived_at: string | null;
    no_show_at: string | null;
    no_show_override_reason: string | null;
}

/** Comes off the price of each guest. An amount is in centavos. */
export interface Discount {
    kind: 'percent' | 'fixed';
    amount: number;
}

export interface AffiliateCode {
    id: number;
    code: string;
    discount: Discount | null;
    starts_on: string | null;
    ends_on: string | null;
    /** How many bookings can get the discount. */
    max_bookings: number | null;
    is_active: boolean;
    /** Nobody for a promo code of the company itself. */
    agent: { id: number; name: string } | null;
}

export interface CancellationRequest {
    id: number;
    /** Null when the guest asked. */
    requester: string | null;
    is_everyone: boolean;
    /** Who it still cancels. */
    guests: string[];
    fee_centavos: number;
    asked_on: string;
    reason: string;
    status: 'pending' | 'accepted' | 'dismissed' | 'withdrawn';
    dismissal_reason: string | null;
}

/** A customer wants to go on another date. */
export interface MoveRequest {
    id: number;
    departs_on: string;
    departure_time: string;
    time_zone: string;
    /** What the booking costs on that date. */
    total_centavos: number;
    asked_on: string;
    note: string | null;
    status: 'pending' | 'approved' | 'refused' | 'withdrawn';
    refusal_reason: string | null;
}

export interface DiscountRequest {
    id: number;
    agent: string;
    discount: Discount;
    reason: string;
    status: 'pending' | 'approved' | 'refused';
    refusal_reason: string | null;
    created_at: string;
}

/** One email about a booking. */
export type PaymentStatus = 'waiting' | 'accepted' | 'refused';

export interface Payment {
    id: number;
    kind: 'payment' | 'refund';
    status: PaymentStatus;
    way: string;
    amount_centavos: number;
    paid_on: string;
    reference: string | null;
    has_proof: boolean;
    /** Empty when the guest sent it. */
    added_by: string | null;
    checked_by: string | null;
    refusal_reason: string | null;
}

/** Money on its way back through a payment provider, or that didn't get there. */
export interface OnlineRefund {
    id: number;
    amount_centavos: number;
    status: 'asked' | 'sent' | 'failed';
    problem: string | null;
    asked_by: string;
    created_at: string;
}

/** What an online payment was for. */
export interface PaidFor {
    kind: 'booking' | 'voucher';
    reference: string;
    /** The lead guest of a booking. */
    name: string | null;
    href: string;
}

/** A guest asked their bank to take back a card payment. */
export interface PaymentDispute {
    id: number;
    status: 'needs_answer' | 'under_review' | 'won' | 'lost';
    amount_centavos: number;
    /** In the provider's words. */
    reason: string | null;
    opened_at: string;
    answer_by: string | null;
    provider: string;
    /** The provider's number for the dispute. */
    reference: string;
    /** The provider's number for the payment. */
    number: string;
    subject: PaidFor;
}

/** Where a booking stands. The server works it out. */
export interface Money {
    owed_centavos: number;
    paid_centavos: number;
    waiting_centavos: number;
    /** Less than nothing when the company owes the guest. */
    left_centavos: number;
    due_now_centavos: number;
    due_on: string;
}

export type PaymentProvider = 'paymongo' | 'maya' | 'xendit' | 'practice';

/** The company's own account at a business that takes cards and e-wallets. */
/** The company's own email service. */
export interface EmailAccount {
    id: number;
    address: string;
    server: string;
    port: number;
    username: string;
    confirmed_at: string | null;
    problem: string | null;
}

export interface PaymentAccount {
    provider: PaymentProvider;
    is_test: boolean;
    key_ending: string;
    tried_at: string | null;
    /** Why guests can't pay with it at the moment. */
    problem: string | null;
}

/** Where guests send money themselves, such as a GCash number. */
export type VoucherStatus = 'unpaid' | 'waiting' | 'active' | 'returned';

/** A gift voucher as the office sees it, without its code. */
export interface GiftVoucher {
    id: number;
    reference: string;
    status: VoucherStatus;
    amount_centavos: number;
    left_centavos: number;
    for_name: string | null;
    message: string | null;
    buyer_name: string | null;
    buyer_email: string | null;
    way: string | null;
    paid_on: string | null;
    payment_number: string | null;
    has_proof: boolean;
    /** Empty when someone bought it on the site. */
    added_by: string | null;
    checked_by: string | null;
    refusal_reason: string | null;
    returned_way: string | null;
    returned_on: string | null;
    returned_by: string | null;
    created_at: string;
}

export interface PaymentWay {
    id: number;
    name: string;
    account_name: string | null;
    account_number: string | null;
    instructions: string | null;
    /** The file name of its QR code. */
    code: string | null;
    retired_at: string | null;
}

export interface GuestEmail {
    id: number;
    kind: string;
    subject: string;
    message: string;
    recipient: string;
    status: 'queued' | 'sent' | 'failed' | 'skipped';
    /** Null when the server sent it, such as a reminder. */
    author: string | null;
    created_at: string;
    sent_at: string | null;
}

/** What an agent sees of a departure. */
export interface Trip {
    id: number;
    title: string;
    status: DepartureStatus;
    departs_on: string;
    departure_time: string;
    time_zone: string;
    meeting_point: string | null;
    cancellation_reason: string | null;
}

/** Seats of a departure that are taken now. */
export interface Taken {
    confirmed: number;
    held: number;
}

export interface Paginated<T> {
    data: T[];
    total: number;
    current_page: number;
    last_page: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

/** What a departure brings in and costs. It says nothing about who has paid. */
export interface Money {
    /** Confirmed guests, the no-shows among them. */
    guests: number;
    owed_centavos: number;
    costs_centavos: number;
    /** In the price, for a government or a port. */
    fees_centavos: number;
    profit_centavos: number;
}

/** One email for everyone who asked for news. */
export interface Newsletter {
    id: number;
    subject: string;
    body: string;
    package_ids: number[];
    sent_at: string | null;
    sent_by: string | null;
    recipients: number | null;
    updated_at: string;
}

/** Where a company runs its trips. The menu and the search of its site follow from it. */
export type TripReach = 'one_area' | 'one_country' | 'several_countries';

/** A place the company goes to, and what it says about it. */
export interface PlaceText {
    name: string;
    slug: string;
    /** Whether visitors can open its page now. */
    has_page: boolean;
    body: string | null;
}
