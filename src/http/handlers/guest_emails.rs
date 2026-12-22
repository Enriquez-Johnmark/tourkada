use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Booking, Guest, GuestEmail, GuestEmailStatus};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    #[default]
    All,
    Failed,
}

#[laravel::query]
pub struct EmailFilters {
    #[default]
    show: Show,
}

/// What guests were told, newest first.
pub async fn index(Query(filters): Query<EmailFilters>) -> laravel::Result<Page> {
    let mut query = GuestEmail::query().with((GuestEmail::author, GuestEmail::booking.with(Booking::guests)));

    if filters.show == Show::Failed {
        query = query.filter(GuestEmail::status.eq(GuestEmailStatus::Failed));
    }

    let emails = query
        .order_by(GuestEmail::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .map(|email| {
            let mut row = summary(&email);
            row["booking"] = json!({
                "id": email.booking.id,
                "reference": email.booking.reference,
                "lead_guest": email.booking.guests.iter().find(|guest| guest.is_lead).and_then(Guest::name),
            });

            row
        });

    Ok(inertia::render(
        "emails/Index",
        props! {
            "emails" => emails,
            "show" => filters.show,
            "failed" => GuestEmail::query().filter(GuestEmail::status.eq(GuestEmailStatus::Failed)).count().await?,
        },
    ))
}

/// The emails of one booking, newest first.
pub async fn of_booking(booking_id: u64) -> laravel::Result<Vec<Value>> {
    let emails = GuestEmail::query()
        .with(GuestEmail::author)
        .filter(GuestEmail::booking_id.eq(booking_id))
        .order_by(GuestEmail::id.desc())
        .get()
        .await?;

    Ok(emails.iter().map(summary).collect())
}

fn summary(email: &GuestEmail) -> Value {
    json!({
        "id": email.id,
        "kind": email.kind,
        "subject": email.subject,
        "message": email.message,
        "recipient": email.recipient,
        "status": email.status,
        "author": email.author.as_ref().map(|author| &author.name),
        "created_at": email.created_at,
        "sent_at": email.sent_at,
    })
}
