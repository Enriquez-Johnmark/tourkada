use std::io::{Cursor, Write};

use laravel::{crypt, db};
use serde_json::{Map, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::models::{GiftVoucher, PackagePhoto, Payment, PaymentWay, TripReport};
use crate::{csv, pictures, tenancy};

/// What the company's file holds. The row policies choose the rows, so every query must run inside the company.
///
/// Sign-in secrets are left out by naming the columns of `users`. Every other table is copied whole.
const FILES: [(&str, &str); 47] = [
    (
        "company.csv",
        "SELECT row_to_json(t)::text AS row FROM companies t WHERE id = current_company_id()",
    ),
    (
        "staff.csv",
        "SELECT row_to_json(t)::text AS row FROM (
             SELECT id, name, email, role, email_verified_at, suspended_at, two_step_confirmed_at, created_at, updated_at
             FROM users
         ) t ORDER BY id",
    ),
    (
        "packages.csv",
        "SELECT row_to_json(t)::text AS row FROM tour_packages t ORDER BY id",
    ),
    (
        "package-photos.csv",
        "SELECT row_to_json(t)::text AS row FROM package_photos t ORDER BY tour_package_id, position",
    ),
    (
        "schedules.csv",
        "SELECT row_to_json(t)::text AS row FROM departure_schedules t ORDER BY id",
    ),
    (
        "blackout-dates.csv",
        "SELECT row_to_json(t)::text AS row FROM blackout_dates t ORDER BY id",
    ),
    (
        "departures.csv",
        "SELECT (to_jsonb(t) - 'private_code')::text AS row FROM departures t ORDER BY id",
    ),
    (
        "departure-staff.csv",
        "SELECT row_to_json(t)::text AS row FROM departure_user t ORDER BY departure_id, user_id",
    ),
    (
        "rooms.csv",
        "SELECT row_to_json(t)::text AS row FROM rooms t ORDER BY id",
    ),
    (
        "trip-reports.csv",
        "SELECT row_to_json(t)::text AS row FROM trip_reports t ORDER BY id",
    ),
    (
        "news-subscribers.csv",
        "SELECT row_to_json(t)::text AS row FROM subscribers t ORDER BY id",
    ),
    (
        "news.csv",
        "SELECT row_to_json(t)::text AS row FROM newsletters t ORDER BY id",
    ),
    (
        "visits.csv",
        "SELECT row_to_json(t)::text AS row FROM visits t ORDER BY day, tour_package_id",
    ),
    (
        "waivers.csv",
        "SELECT row_to_json(t)::text AS row FROM waivers t ORDER BY id",
    ),
    (
        "vehicles.csv",
        "SELECT row_to_json(t)::text AS row FROM vehicles t ORDER BY id",
    ),
    (
        "boat-trips.csv",
        "SELECT row_to_json(t)::text AS row FROM boat_trips t ORDER BY id",
    ),
    (
        "boat-photos.csv",
        "SELECT row_to_json(t)::text AS row FROM boat_photos t ORDER BY id",
    ),
    (
        "boat-closed-days.csv",
        "SELECT row_to_json(t)::text AS row FROM boat_closures t ORDER BY id",
    ),
    (
        "rides.csv",
        "SELECT row_to_json(t)::text AS row FROM rides t ORDER BY id",
    ),
    (
        "ride-vehicles.csv",
        "SELECT row_to_json(t)::text AS row FROM ride_vehicle t ORDER BY ride_id, vehicle_id",
    ),
    (
        "departure-vehicles.csv",
        "SELECT row_to_json(t)::text AS row FROM departure_vehicle t ORDER BY departure_id, vehicle_id",
    ),
    (
        "bookings.csv",
        "SELECT row_to_json(t)::text AS row FROM bookings t ORDER BY id",
    ),
    (
        "guests.csv",
        "SELECT row_to_json(t)::text AS row FROM guests t ORDER BY id",
    ),
    (
        "payments.csv",
        "SELECT (to_jsonb(t) - 'reference_key' - 'phone_key')::text AS row FROM payments t ORDER BY id",
    ),
    (
        "invoices.csv",
        "SELECT (to_jsonb(t) - 'number_key')::text AS row FROM invoices t ORDER BY id",
    ),
    (
        "gift-vouchers.csv",
        "SELECT (to_jsonb(t) - 'reference_key')::text AS row FROM gift_vouchers t ORDER BY id",
    ),
    (
        "online-payments.csv",
        "SELECT (to_jsonb(t) - 'url')::text AS row FROM online_payments t ORDER BY id",
    ),
    (
        "payment-disputes.csv",
        "SELECT row_to_json(t)::text AS row FROM payment_disputes t ORDER BY id",
    ),
    (
        "online-refunds.csv",
        "SELECT row_to_json(t)::text AS row FROM online_refunds t ORDER BY id",
    ),
    (
        "email-service.csv",
        "SELECT (to_jsonb(t) - 'password')::text AS row FROM email_accounts t",
    ),
    (
        "payment-accounts.csv",
        "SELECT (to_jsonb(t) - 'secret_key' - 'public_key')::text AS row FROM payment_accounts t ORDER BY id",
    ),
    (
        "payment-ways.csv",
        "SELECT row_to_json(t)::text AS row FROM payment_ways t ORDER BY id",
    ),
    (
        "guest-emails.csv",
        "SELECT row_to_json(t)::text AS row FROM guest_emails t ORDER BY id",
    ),
    (
        "date-changes.csv",
        "SELECT row_to_json(t)::text AS row FROM date_changes t ORDER BY id",
    ),
    (
        "date-change-answers.csv",
        "SELECT row_to_json(t)::text AS row FROM date_change_answers t ORDER BY id",
    ),
    (
        "affiliate-codes.csv",
        "SELECT row_to_json(t)::text AS row FROM affiliate_codes t ORDER BY id",
    ),
    (
        "cancellation-requests.csv",
        "SELECT row_to_json(t)::text AS row FROM cancellation_requests t ORDER BY id",
    ),
    (
        "move-requests.csv",
        "SELECT row_to_json(t)::text AS row FROM move_requests t ORDER BY id",
    ),
    (
        "messages.csv",
        "SELECT row_to_json(t)::text AS row FROM conversations t ORDER BY id",
    ),
    (
        "message-texts.csv",
        "SELECT row_to_json(t)::text AS row FROM conversation_messages t ORDER BY id",
    ),
    (
        "waiting-list.csv",
        "SELECT row_to_json(t)::text AS row FROM waiting_list_entries t ORDER BY id",
    ),
    (
        "date-wishes.csv",
        "SELECT row_to_json(t)::text AS row FROM date_wishes t ORDER BY id",
    ),
    (
        "posts.csv",
        "SELECT row_to_json(t)::text AS row FROM posts t ORDER BY id",
    ),
    (
        "place-texts.csv",
        "SELECT row_to_json(t)::text AS row FROM place_texts t ORDER BY id",
    ),
    (
        "reviews.csv",
        "SELECT row_to_json(t)::text AS row FROM reviews t ORDER BY id",
    ),
    (
        "discount-requests.csv",
        "SELECT row_to_json(t)::text AS row FROM discount_requests t ORDER BY id",
    ),
    (
        "audit-log.csv",
        "SELECT row_to_json(t)::text AS row FROM audit_logs t ORDER BY id",
    ),
];

/// Columns that the database keeps encrypted. The company gets its own records in plain text.
const ENCRYPTED: [(&str, &str); 13] = [
    ("trip-reports.csv", "body"),
    ("bookings.csv", "emergency_contact_name"),
    ("bookings.csv", "emergency_contact_number"),
    ("bookings.csv", "guest_request"),
    ("bookings.csv", "pickup_address"),
    ("bookings.csv", "dropoff_address"),
    ("bookings.csv", "flight_number"),
    ("bookings.csv", "office_note"),
    ("bookings.csv", "invoice_name"),
    ("bookings.csv", "invoice_address"),
    ("bookings.csv", "invoice_tax_number"),
    ("guests.csv", "birthday"),
    ("guests.csv", "address"),
];

/// Everything the current company owns, as one zip file of spreadsheets and pictures.
pub async fn zip() -> laravel::Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));

    for (name, sql) in FILES {
        let rows = db::transaction(async |tx| tx.query(sql).select().await).await?;
        let mut rows = rows
            .iter()
            .map(|row| Ok(serde_json::from_str(&row.try_get::<String>("row")?)?))
            .collect::<laravel::Result<Vec<Map<String, Value>>>>()?;

        for (_, column) in ENCRYPTED.iter().filter(|(file, _)| *file == name) {
            for row in &mut rows {
                if let Some(Value::String(text)) = row.get(*column) {
                    let text = match *column {
                        "birthday" => crypt::decrypt(text)?,
                        _ => crypt::decrypt_string(text)?,
                    };
                    row.insert((*column).to_owned(), text.into());
                }
            }
        }

        archive.start_file(name, SimpleFileOptions::default())?;
        archive.write_all(csv::file(&sheet(&rows)).as_bytes())?;
    }

    for file in pictures().await? {
        if let Some(contents) = pictures::read(&file).await? {
            // Pictures are already compressed...
            let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            archive.start_file(format!("pictures/{file}"), options)?;
            archive.write_all(&contents)?;
        }
    }

    Ok(archive.finish()?.into_inner())
}

/// The logo, and the largest copy of the company's own photos, of each package photo and of the photos in trip reports.
async fn pictures() -> laravel::Result<Vec<String>> {
    let company = tenancy::company().await?;
    let own: Vec<String> = [&company.about_photo, &company.headline_photo, &company.bir_certificate]
        .into_iter()
        .flatten()
        .filter_map(|photo| photo.files().pop())
        .collect();
    let photos = PackagePhoto::query().order_by(PackagePhoto::id.asc()).get().await?;
    let photos = photos.iter().filter_map(|photo| photo.files().pop());

    let reports = TripReport::query().order_by(TripReport::id.asc()).get().await?;
    let reports = reports.iter().filter_map(|report| report.photo.as_ref()?.files().pop());

    let proofs = Payment::query().order_by(Payment::id.asc()).get().await?;
    let proofs = proofs
        .iter()
        .filter_map(|payment| payment.proof.as_ref()?.files().pop());
    let vouchers = GiftVoucher::query().order_by(GiftVoucher::id.asc()).get().await?;
    let voucher_proofs = vouchers
        .iter()
        .filter_map(|voucher| voucher.proof.as_ref()?.files().pop());
    let ways = PaymentWay::query().order_by(PaymentWay::id.asc()).get().await?;
    let codes = ways.iter().filter_map(|way| way.code.as_ref()?.files().pop());

    Ok(company
        .logo
        .into_iter()
        .chain(own)
        .chain(photos)
        .chain(reports)
        .chain(proofs)
        .chain(voucher_proofs)
        .chain(codes)
        .collect())
}

fn sheet(rows: &[Map<String, Value>]) -> String {
    let Some(first) = rows.first() else {
        return csv::row(["Nothing here yet"]);
    };
    let mut sheet = csv::row(first.keys());

    for row in rows {
        sheet.push_str(&csv::row(row.values().map(text)));
    }

    sheet
}

fn text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}
