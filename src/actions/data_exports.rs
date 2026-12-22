use std::io::{Cursor, Write};

use laravel::db;
use serde_json::{Map, Value};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::csv;

/// What the company's file holds. The row policies choose the rows, so every query must run inside the company.
///
/// Sign-in secrets are left out by naming the columns of `users`. Every other table is copied whole.
const FILES: [(&str, &str); 13] = [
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
        "schedules.csv",
        "SELECT row_to_json(t)::text AS row FROM departure_schedules t ORDER BY id",
    ),
    (
        "blackout-dates.csv",
        "SELECT row_to_json(t)::text AS row FROM blackout_dates t ORDER BY id",
    ),
    (
        "departures.csv",
        "SELECT row_to_json(t)::text AS row FROM departures t ORDER BY id",
    ),
    (
        "departure-staff.csv",
        "SELECT row_to_json(t)::text AS row FROM departure_user t ORDER BY departure_id, user_id",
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
        "affiliate-codes.csv",
        "SELECT row_to_json(t)::text AS row FROM affiliate_codes t ORDER BY id",
    ),
    (
        "cancellation-requests.csv",
        "SELECT row_to_json(t)::text AS row FROM cancellation_requests t ORDER BY id",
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

/// Everything the current company owns, as one zip file of spreadsheets.
pub async fn zip() -> laravel::Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));

    for (name, sql) in FILES {
        let rows = db::transaction(async |tx| tx.query(sql).select().await).await?;
        let rows = rows
            .iter()
            .map(|row| Ok(serde_json::from_str(&row.try_get::<String>("row")?)?))
            .collect::<laravel::Result<Vec<Map<String, Value>>>>()?;

        archive.start_file(name, SimpleFileOptions::default())?;
        archive.write_all(csv::file(&sheet(&rows)).as_bytes())?;
    }

    Ok(archive.finish()?.into_inner())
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
