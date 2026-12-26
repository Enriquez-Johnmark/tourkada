import { describeFees } from '@/components/fee-table';
import {
    countryName,
    formatDateTime,
    formatDay,
    formatDiscount,
    formatPesos,
    formatTime,
    formatWeekdays,
    hiddenReasons,
    reachNames,
    sourceNames,
} from '@/lib/format';
import { describeMeals } from '@/lib/route';
import type { BookingSource, Discount, HiddenBecause, ItineraryDay, TripReach } from '@/types';

export type Fields = Record<string, unknown>;

/** What each audit entry says the person did. The record it was done to follows. */
export const actionNames: Record<string, string> = {
    logged_in: 'signed in',
    login_failed: 'Failed sign-in for',
    login_blocked: 'was refused: account suspended',
    login_throttled: 'Too many sign-in attempts for',
    logged_out: 'signed out',
    password_reset: 'chose a new password with a link',
    password_changed: 'changed their password',
    two_step_asked: 'entered their password and was asked for a code',
    two_step_failed: 'Wrong sign-in code for',
    two_step_enabled: 'turned on two-step sign-in',
    two_step_disabled: 'turned off two-step sign-in',
    recovery_code_used: 'signed in with a recovery code',
    recovery_codes_renewed: 'made new recovery codes',
    invitation_accepted: 'accepted their invitation',
    staff_invited: 'added',
    staff_invitation_resent: 'resent the invitation to',
    staff_password_reset_sent: 'sent a password link to',
    staff_updated: 'edited',
    staff_suspended: 'suspended',
    staff_reinstated: 'reinstated',
    staff_signed_out: 'signed out every device of',
    staff_two_step_reset: 'reset the two-step sign-in of',
    staff_deleted: 'deleted the account of',
    package_created: 'created',
    package_updated: 'edited',
    package_published: 'published',
    package_unpublished: 'unpublished',
    package_archived: 'archived',
    package_restored: 'restored',
    package_photo_added: 'added a photo to',
    package_photo_described: 'described a photo of',
    package_photo_moved: 'moved a photo of',
    package_photo_removed: 'removed a photo from',
    conversation_started: 'wrote to the company',
    conversation_answered: 'answered',
    conversation_noted: 'added a private note to',
    conversation_assigned: 'chose who looks after',
    conversation_deleted: 'deleted',
    guest_details_deleted: 'deleted the guest details in',
    guest_details_exported: 'downloaded the guest details in',
    conversation_resolved: 'resolved',
    conversation_reopened: 'reopened',
    post_created: 'wrote',
    post_updated: 'edited',
    post_published: 'published',
    post_unpublished: 'took off the site',
    post_deleted: 'deleted the post',
    departure_created: 'created',
    departure_updated: 'edited',
    departure_scheduled: 'scheduled',
    departure_confirmed: 'confirmed',
    departure_completed: 'completed',
    departure_cancelled: 'cancelled',
    departure_moved: 'moved every guest of',
    date_change_proposed: 'asked the guests to move from',
    date_change_withdrawn: 'withdrew the date change of',
    departure_staff_changed: 'changed the staff of',
    departure_vehicles_changed: 'changed the vans and boats of',
    rooms_changed: 'changed the rooms of',
    costs_changed: 'changed the costs of',
    news_created: 'wrote the news',
    news_updated: 'changed the news',
    news_deleted: 'deleted the news',
    news_sent: 'sent the news',
    news_joined: 'asked for the news of',
    news_left: 'stopped the news of',
    trip_reported: 'reported about',
    trip_report_resolved: 'dealt with a report about',
    trip_report_deleted: 'deleted a report about',
    departure_deleted: 'deleted the draft',
    schedule_created: 'created the schedule for',
    schedule_updated: 'edited the schedule for',
    schedule_deleted: 'deleted the schedule for',
    blackout_added: 'added blackout dates for',
    blackout_removed: 'removed blackout dates for',
    ride_added: 'added the ride',
    ride_updated: 'edited the ride',
    ride_removed: 'removed the ride',
    vehicle_added: 'added the van or boat',
    vehicle_updated: 'edited the van or boat',
    vehicle_retired: 'took out of use',
    vehicle_returned: 'put back in use',
    vehicle_photo_added: 'added a photo to',
    vehicle_photo_removed: 'removed a photo from',
    vehicle_closed: 'closed some days of',
    vehicle_reopened: 'opened closed days again of',
    company_created: 'added',
    notice_added: 'told something to',
    notice_removed: 'removed a notice to',
    support_allowed: 'opened support access to',
    support_stopped: 'closed support access to',
    support_visit_started: 'started a support visit to',
    company_data_exported: 'downloaded everything of',
    company_updated: 'changed the settings of',
    place_text_created: 'wrote the text about',
    place_text_updated: 'edited the text about',
    place_text_deleted: 'removed the text about',
    company_suspended: 'suspended',
    company_reinstated: 'reinstated',
    company_closed: 'closed',
    company_reopened: 'reopened',
    booking_created: 'created',
    booking_updated: 'edited',
    booking_held: 'held the seats of',
    booking_confirmed: 'confirmed',
    booking_cancelled: 'cancelled',
    booking_moved: 'moved',
    cancellation_requested: 'asked to cancel guests on',
    cancellation_withdrawn: 'withdrew the request to cancel on',
    cancellation_dismissed: 'dismissed a request to cancel on',
    move_requested: 'asked for another date for',
    move_withdrawn: 'withdrew the request to move',
    move_refused: 'refused another date for',
    discount_requested: 'asked for a discount on',
    discount_approved: 'approved a discount on',
    points_given: 'gave the agent points for',
    discount_refused: 'refused a discount on',
    waiver_signed: 'signed the waiver of',
    payment_sent: 'sent a payment to check for',
    payment_recorded: 'added a payment to',
    payment_accepted: 'accepted a payment for',
    payment_refused: 'refused a payment for',
    refund_recorded: 'added a refund to',
    refund_asked: 'sent money back online for',
    balance_excepted: 'let guests join who still owe money on',
    payment_received: 'paid online for',
    gift_voucher_ordered: 'ordered the gift voucher',
    gift_voucher_sold: 'sold the gift voucher',
    gift_voucher_payment_sent: 'sent the receipt for the gift voucher',
    gift_voucher_accepted: 'accepted the payment for the gift voucher',
    gift_voucher_refused: 'refused the payment for the gift voucher',
    gift_voucher_paid: 'paid online for the gift voucher',
    gift_voucher_emailed: 'sent the email again about the gift voucher',
    gift_voucher_returned: 'gave the money back for the gift voucher',
    difference_left: 'left an online payment that differs from the provider on',
    invoice_added: 'added the number of an invoice to',
    invoice_removed: 'took the number of an invoice off',
    invoice_not_needed: 'said that no invoice is needed for',
    invoice_needed: 'said that an invoice is needed after all for',
    payment_account_connected: 'let guests pay online with',
    payment_account_removed: 'stopped online payments with',
    email_account_saved: 'set up the email service of',
    email_account_confirmed: 'let guests get emails from',
    email_account_removed: 'stopped the email service of',
    payment_way_added: 'added the way to pay',
    payment_way_updated: 'changed the way to pay',
    payment_way_retired: 'hid from guests the way to pay',
    payment_way_returned: 'showed again to guests the way to pay',
    review_written: 'reviewed the trip of',
    review_changed: 'changed the review of',
    review_deleted: 'deleted the review of',
    review_answered: 'replied to the review of',
    review_answer_removed: 'removed the reply to the review of',
    waiting_list_joined: 'joined the waiting list of',
    waiting_list_told: 'told someone who waits about free seats on',
    waiting_list_left: 'took someone off the waiting list of',
    date_wished: 'asked to hear about the first date of',
    date_wishes_told: 'told those who asked about the date of',
    date_wish_removed: 'removed someone who asked about the date of',
    review_hidden: 'took off the site the review of',
    review_shown: 'put back on the site the review of',
    affiliate_code_created: 'created the code',
    affiliate_code_updated: 'edited the code',
    affiliate_code_deleted: 'deleted the code',
    guest_added: 'added a guest to',
    guest_updated: 'edited a guest of',
    guest_cancelled: 'cancelled a guest of',
    lead_guest_changed: 'changed the lead guest of',
    guest_arrived: 'marked a guest as arrived on',
    guest_no_show: 'marked a guest as a no-show on',
    guest_mark_removed: 'removed a check-in mark from',
    no_show_overridden: 'overrode a no-show on',
    guest_emailed: 'emailed the guest of',
    guest_list_exported: 'exported the guest list of',
};

const fieldNames: Record<string, string> = {
    slug: 'Web address',
    vehicles: 'Vans and boats',
    rooms: 'Guests in each room',
    retired_at: 'Out of use since',
    body: 'Text',
    about: 'About page',
    about_photo: 'Photo of the About page',
    headline: 'Headline',
    theme: 'Theme',
    headline_text: 'Line under the headline',
    headline_photo: 'Photo of the first page',
    questions: 'Common questions',
    asks_for_reviews: 'Asks for reviews',
    takes_private_trips: 'Offers private trips',
    sends_news: 'Sends news by email',
    sells_gift_vouchers: 'Sells gift vouchers',
    rents_boats: 'Rents out whole boats',
    rents_vans: 'Rents out vans with a driver',
    ride_details: 'Pick-up, drop-off or flight',
    waiting: 'Price for waiting',
    minutes: 'How long it takes',
    minutes_before: 'Drive to the pick-up',
    minutes_after: 'Until the van is back and rested',
    first_pickup: 'First pick-up',
    last_pickup: 'Last pick-up',
    is_offered: 'Guests can book the whole boat',
    overnight_guests: 'Guests who can sleep on board',
    included_guests: 'Guests in the price of the boat',
    extra_guest_centavos: 'Price of an extra guest',
    trips: 'Trips and prices',
    package_ids: 'Trips it shows',
    waiver: 'Waiver',
    needs_waiver: 'Guests sign the waiver',
    is_private: 'Private trip',
    tax_name: 'Registered name',
    tax_number: 'TIN',
    tax_address: 'Registered address',
    is_vat_registered: 'Registered for VAT',
    gives_receipts: 'Gives payment receipts',
    invoices_since: 'Keeps track of invoices since',
    bir_certificate: 'BIR certificate',
    issued_on: 'Day on the invoice',
    no_invoice_reason: 'Reason',
    hidden_because: 'Reason',
    cover: 'Photo',
    min_pax: 'Minimum guests',
    max_pax: 'Maximum guests',
    departs_on: 'Date',
    two_step_confirmed_at: 'Two-step sign-in',
    decision_on: 'Decision date',
    max_bookings: 'Limit',
    place: 'Place',
    country: 'Country',
    trip_reach: 'Where it runs trips',
    pickup_place: 'Pick-up',
    kinds: 'Kinds',
    activity_level: 'Activity level',
    highlights: 'Highlights',
    good_for: 'Good for',
    not_for: 'Not for',
    shows_until: 'Shows until',
    own_price_centavos: 'Price of this date',
    starts_on: 'First day',
    ends_on: 'Last day',
    details_changed: 'Details changed',
    guests_confirmed: 'Guests confirmed',
    held_until: 'Held until',
    total_centavos: 'Total',
    source: 'Came from',
    until: 'Until',
    is_active: 'Works',
};

export function Changes({ before, after }: { before: Fields | null; after: Fields | null }) {
    const fields = Object.keys(after ?? before ?? {});

    if (fields.length === 0) {
        return null;
    }

    return (
        <details className="text-sm">
            <summary className="w-fit cursor-pointer text-muted-foreground hover:text-foreground">
                {before && after ? `${fields.length} ${fields.length === 1 ? 'field' : 'fields'} changed` : 'Details'}
            </summary>
            <dl className="mt-2 grid gap-2">
                {fields.map((field) => (
                    <div key={field} className="grid gap-x-4 sm:grid-cols-[12rem_1fr]">
                        <dt className="text-muted-foreground">{fieldName(field)}</dt>
                        <dd className="min-w-0 break-words whitespace-pre-wrap">
                            {before && field in before && after && (
                                <>
                                    <del className="text-muted-foreground">{displayValue(field, before[field])}</del>
                                    {' → '}
                                </>
                            )}
                            {displayValue(field, (after ?? before)?.[field])}
                        </dd>
                    </div>
                ))}
            </dl>
        </details>
    );
}

function fieldName(field: string): string {
    if (field in fieldNames) {
        return fieldNames[field];
    }

    const words = field.replace(/_centavos$/, '').replaceAll('_', ' ');

    return words.charAt(0).toUpperCase() + words.slice(1);
}

/** One day in a few lines. Days from before stops, meals and beds have none. */
function describeDay({ title, description, stops = [], meals = [], stay }: Partial<ItineraryDay>, index: number) {
    return [
        `Day ${index + 1}: ${title}`,
        description,
        stops.length > 0 && `Stops: ${stops.map(({ name }) => name).join(', ')}`,
        meals.length > 0 && `Meals: ${describeMeals(meals)}`,
        stay && `Sleep: ${stay}`,
    ]
        .filter(Boolean)
        .join('\n');
}

function displayValue(field: string, value: unknown): string {
    if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) {
        return '(empty)';
    }

    if (field.endsWith('_centavos') && typeof value === 'number') {
        return formatPesos(value);
    }

    if (field.endsWith('_at') && typeof value === 'string') {
        return formatDateTime(value);
    }

    if (field.endsWith('_on') && typeof value === 'string') {
        return formatDay(value);
    }

    if (field === 'cancellation_fees' && Array.isArray(value)) {
        return describeFees(value).join('\n');
    }

    if (field === 'discount') {
        return formatDiscount(value as Discount);
    }

    if (field === 'weekdays' && Array.isArray(value)) {
        return formatWeekdays(value);
    }

    if (field === 'departure_time' && typeof value === 'string') {
        return formatTime(value);
    }

    if ((field === 'held_until' || field === 'answer_by') && typeof value === 'string') {
        return formatDateTime(value);
    }

    if (field === 'source' && typeof value === 'string') {
        return sourceNames[value as BookingSource] ?? value;
    }

    if (field === 'hidden_because' && typeof value === 'string') {
        return hiddenReasons[value as HiddenBecause] ?? value;
    }

    if (field === 'trip_reach' && typeof value === 'string') {
        return reachNames[value as TripReach] ?? value;
    }

    if (field === 'country' && typeof value === 'string') {
        return countryName(value);
    }

    if (field === 'logo') {
        return 'Picture';
    }

    if (field === 'itinerary' && Array.isArray(value)) {
        return value.map(describeDay).join('\n');
    }

    if (field === 'mark') {
        return value === 'arrived' ? 'Arrived' : 'No-show';
    }

    if (field === 'details_changed' && Array.isArray(value)) {
        return value.map(fieldName).join(', ');
    }

    if (Array.isArray(value)) {
        return value.map((item) => displayValue(field, item)).join('\n');
    }

    if (field === 'per') {
        return value === 'booking' ? 'for the whole booking' : 'for one guest';
    }

    if (typeof value === 'object') {
        return Object.entries(value)
            .map(([key, item]) => displayValue(key, item))
            .join(': ');
    }

    return typeof value === 'string' ? value : JSON.stringify(value);
}
