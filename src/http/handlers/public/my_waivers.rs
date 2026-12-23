use laravel::context;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::{audit, tickets, waivers};
use crate::connection;
use crate::http::handlers::public::tickets::of_link;

#[laravel::input]
#[validate(anyone)]
pub struct MyWaiverForm {
    #[validate(required, max_items(1000), label = "guests")]
    guests: Vec<u64>,
    #[validate(required, max_length(150), label = "full name")]
    name: String,
    #[validate(accepted)]
    agreed: bool,
    /// The words on the page.
    #[validate(required)]
    words: String,
}

/// The page where guests read and sign, from a link in their emails. It shows no more about them than the ticket.
pub async fn show(Params((_, id)): Params<(String, u64)>, request: Request) -> laravel::Result<Page> {
    let booking = of_link(id).await?;
    let package = &booking.departure.tour_package;
    let words = waivers::words(package).await?.or_abort(404)?;
    let signed = waivers::of(package, [&booking]).await?;
    let is_open = tickets::is_valid(&booking)?;
    let mut guests: Vec<_> = waivers::confirmed(&booking).collect();
    guests.sort_by_key(|guest| (!guest.is_lead, guest.id));
    let guests: Vec<Value> = guests
        .iter()
        .map(|guest| {
            let waiver = signed.by(guest);

            json!({
                "id": guest.id,
                "name": guest.name(),
                "signed_by": waiver.and_then(|waiver| waiver.signed_by.as_ref()),
                "signed_at": waiver.map(|waiver| waiver.signed_at),
            })
        })
        .collect();

    Ok(inertia::render(
        "public/Waiver",
        props! {
            "action" => request.full_url(),
            "is_open" => is_open,
            "words" => words,
            "guests" => if is_open { guests } else { Vec::new() },
            "reference" => &booking.reference,
            "title" => &package.title,
            "departs_on" => booking.departure.departs_on,
        },
    ))
}

pub async fn store(
    Params((_, id)): Params<(String, u64)>,
    input: ValidRequest<MyWaiverForm>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    for key in [format!("waivers:{id}"), format!("waivers:{}", connection::of(&request))] {
        // A guide's phone goes around a whole group, so this is higher than for other forms...
        if rate_limit::attempt(&key, Limit::per(100, 1.hour())).await?.is_err() {
            invalid!(status => "There were too many tries. Wait a while, then try again.");
        }
    }

    context::add_hidden(audit::CUSTOMER, true);
    waivers::sign(id, &form.guests, &form.name, &form.words).await?;
    inertia::flash("toast", "Signed. Thank you!")?;

    Ok(Redirect::to(request.full_url()))
}
