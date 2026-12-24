use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::bookings::guest_label;
use crate::actions::{guest_details, reviews};
use crate::csv;
use crate::models::{GiftVoucherStatus, PortalPolicy, User};
use crate::{philippine_time, tenancy};

#[laravel::query]
pub struct PersonQuery {
    /// An email address or a booking reference.
    #[default]
    search: String,
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_company))]
pub struct PersonForm {
    #[validate(required, max_length(255))]
    search: String,
}

/// What the company keeps about one person.
pub async fn show(Query(query): Query<PersonQuery>) -> laravel::Result<Page> {
    let search = query.search.trim();
    let found = guest_details::find(search).await?;
    let mut bookings: Vec<Value> = Vec::new();

    for booking in &found.bookings {
        let guests = guest_details::guests_of(booking, search);
        let is_everyone = guests.len() == booking.guests.len();
        bookings.push(json!({
                "id": booking.id,
                "reference": booking.reference,
                "title": booking.departure.tour_package.title,
                "departs_on": booking.departure.departs_on,
                "guests": guests.into_iter().map(guest_label).collect::<Vec<_>>(),
                "is_over": guest_details::is_over(booking)?,
                "is_deleted": booking.guest_details_deleted_at.is_some(),
                "has_review": is_everyone && reviews::of_booking(booking.id).await?.is_some(),
        }));
    }

    let conversations: Vec<Value> = found
        .conversations
        .iter()
        .map(|conversation| {
            json!({
                "id": conversation.id,
                "reference": conversation.reference,
                "subject": conversation.subject,
                "last_message_at": conversation.last_message_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "settings/GuestDetails",
        props! {
            "months" => tenancy::company().await?.guest_details_months,
            "search" => search,
            "bookings" => bookings,
            "conversations" => conversations,
            "wishes" => found.wishes.iter().map(|wish| json!({
                "id": wish.id,
                "title": wish.tour_package.title,
            })).collect::<Vec<_>>(),
            "gets_news" => !found.subscribers.is_empty(),
            "vouchers" => found.vouchers.iter().map(|voucher| json!({
                "id": voucher.id,
                "reference": voucher.reference,
                "amount_centavos": voucher.amount_centavos,
                "is_waiting": voucher.status == GiftVoucherStatus::Waiting,
            })).collect::<Vec<_>>(),
            "waiting" => found.waiting.iter().map(|entry| json!({
                "id": entry.id,
                "title": entry.departure.tour_package.title,
                "departs_on": entry.departure.departs_on,
            })).collect::<Vec<_>>(),
        },
    ))
}

pub async fn download(
    Authenticated(actor): Authenticated<User>,
    Query(query): Query<PersonQuery>,
) -> laravel::Result<Download> {
    let sheet = guest_details::sheet(&actor, &query.search).await?;

    Ok(csv::download(
        format!("guest-details-{}.csv", philippine_time::today()?),
        &sheet,
    ))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PersonForm>,
) -> laravel::Result<Redirect> {
    let deleted = guest_details::delete(&actor, &form.search).await?;

    if deleted.bookings
        + deleted.conversations
        + deleted.waiting
        + deleted.wishes
        + deleted.subscribers
        + deleted.vouchers
        == 0
    {
        invalid!(search => if deleted.kept_vouchers > 0 {
            "First accept or refuse the receipt for their gift voucher. Then delete the details."
        } else {
            "There is nothing to delete now. A booking keeps its details until the trip is over."
        });
    }

    let count = |number: usize, name: &str| format!("{number} {name}{}", if number == 1 { "" } else { "s" });
    let mut text = format!(
        "Deleted the details in {} and {}.",
        count(deleted.bookings, "booking"),
        count(deleted.conversations, "conversation")
    );

    if deleted.waiting > 0 {
        text += &format!(" Took them off {}.", count(deleted.waiting, "waiting list"));
    }

    if deleted.wishes > 0 {
        text += " They don't hear about new dates any more.";
    }

    if deleted.subscribers > 0 {
        text += " They get no more news.";
    }

    if deleted.vouchers > 0 {
        text += &format!(
            " Took the names off {}, and its code still works.",
            count(deleted.vouchers, "gift voucher")
        );
    }

    if deleted.kept > 0 {
        text += &format!(" {} still to come and kept them.", count(deleted.kept, "booking"));
    }

    inertia::flash("toast", text)?;

    // Without the address they were found by...
    Ok(redirect!(show))
}
