use laravel::inertia;
use laravel::prelude::*;

use crate::actions::invoices::{self, Buyer};
use crate::models::{Booking, PortalPolicy, User};
use crate::rules;

/// Whose name goes on the invoice, from the office or from the guest.
#[laravel::input]
pub struct BuyerFields {
    #[validate(required, max_length(200), label = "name")]
    name: String,
    #[validate(required, max_length(500), label = "address")]
    address: String,
    /// Any country's number, or none.
    #[validate(max_length(40), label = "TIN")]
    tax_number: Option<String>,
}

impl BuyerFields {
    pub fn read(self) -> Buyer {
        Buyer {
            name: self.name,
            address: self.address,
            tax_number: self.tax_number.map(|text| rules::tax_number(&text).unwrap_or(text)),
        }
    }
}

#[laravel::input]
#[validate(authorize(PortalPolicy::manage_packages))]
pub struct BuyerForm {
    #[validate(required)]
    buyer: BuyerFields,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    booking: Booking,
    Valid(form): Valid<BuyerForm>,
) -> laravel::Result<Redirect> {
    invoices::change_buyer(Some(&actor), booking.id, Some(form.buyer.read())).await?;
    inertia::flash("toast", "Saved. The invoice goes in this name.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, booking: Booking) -> laravel::Result<Redirect> {
    invoices::change_buyer(Some(&actor), booking.id, None).await?;
    inertia::flash("toast", "Removed. The invoice goes in the lead guest's name.")?;

    Ok(Redirect::back())
}
