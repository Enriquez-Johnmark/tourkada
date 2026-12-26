pub mod audit;
pub mod boat_photos;
pub mod boats;
pub mod booking_codes;
pub mod bookings;
pub mod cancellation_requests;
pub mod check_ins;
pub mod companies;
pub mod conversations;
pub mod costs;
pub mod data_exports;
pub mod date_changes;
pub mod date_wishes;
pub mod demonstrations;
pub mod departure_alerts;
pub mod departures;
pub mod discounts;
pub mod email_accounts;
pub mod extras;
pub mod gift_vouchers;
pub mod guest_details;
pub mod guest_emails;
pub mod imports;
pub mod invoices;
pub mod move_requests;
pub mod news;
pub mod office_alerts;
pub mod one_time_codes;
pub mod online_bookings;
pub mod online_payments;
pub mod online_refunds;
pub mod package_photos;
pub mod packages;
pub mod payment_matching;
pub mod payment_ways;
pub mod payments;
pub mod pickups;
pub mod points;
pub mod posts;
pub mod reviews;
pub mod rides;
pub mod rooms;
pub mod schedules;
pub mod seats;
pub mod staff;
pub mod support;
pub mod tickets;
pub mod trip_reports;
pub mod two_step;
pub mod vehicles;
pub mod visits;
pub mod waiting_list;
pub mod waivers;

use laravel::db;

/// Do all of this or none of it.
///
/// The work is kept on the heap. One of these often runs inside another, and a thread's stack is too small for several.
pub async fn atomically<T>(work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    Box::pin(db::transaction(async |_| Box::pin(work()).await)).await
}
