use std::collections::HashMap;
use std::ops::Add;

use laravel::model::update;
use serde::Serialize;
use serde_json::json;

use crate::actions::departures::lock;
use crate::actions::{atomically, audit};
use crate::mail::pesos;
use crate::models::{AuditAction, Booking, Cost, CostPer, Departure, User};

/// What a departure brings in and costs. It says nothing about who has paid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Money {
    /// Confirmed guests, the no-shows among them, because their food and seats were ordered.
    pub guests: i64,
    pub owed_centavos: i64,
    /// In the price, and passed on to a government or a port. Nobody pays it for a no-show.
    pub fees_centavos: i64,
    pub costs_centavos: i64,
    pub profit_centavos: i64,
}

impl Add for Money {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            guests: self.guests + other.guests,
            owed_centavos: self.owed_centavos + other.owed_centavos,
            fees_centavos: self.fees_centavos + other.fees_centavos,
            costs_centavos: self.costs_centavos + other.costs_centavos,
            profit_centavos: self.profit_centavos + other.profit_centavos,
        }
    }
}

/// Needs the packages.
pub async fn money(departures: &[Departure]) -> laravel::Result<HashMap<u64, Money>> {
    let ids: Vec<u64> = departures.iter().map(|departure| departure.id).collect();
    let bookings = Booking::query()
        .with(Booking::guests)
        .filter(Booking::departure_id.is_in(ids))
        .get()
        .await?;
    let mut money: HashMap<u64, Money> = HashMap::new();

    for departure in departures {
        let mut sum = Money::default();

        for booking in bookings.iter().filter(|booking| booking.departure_id == departure.id) {
            for guest in booking.guests.iter() {
                sum.owed_centavos += booking.owed_by(guest, departure.departs_on)?;
                let is_coming = guest.confirmed_at.is_some() && guest.cancelled_at.is_none();
                sum.guests += i64::from(is_coming);

                if is_coming && guest.no_show_at.is_none() {
                    sum.fees_centavos += departure.tour_package.fees_in_price();
                }
            }
        }

        sum.costs_centavos = departure
            .costs
            .iter()
            .map(|cost| match cost.per {
                CostPer::Trip => cost.centavos,
                CostPer::Guest => cost.centavos * sum.guests,
            })
            .sum();
        sum.profit_centavos = sum.owed_centavos - sum.fees_centavos - sum.costs_centavos;
        money.insert(departure.id, sum);
    }

    Ok(money)
}

/// The latest trip of the same package that has a list of costs.
pub async fn latest_with_costs(departure: &Departure) -> laravel::Result<Option<Departure>> {
    Ok(Departure::query()
        .filter(
            Departure::tour_package_id.eq(departure.tour_package_id)
                & Departure::id.ne(departure.id)
                & Departure::departs_on.le(departure.departs_on),
        )
        .order_by(Departure::departs_on.desc())
        .order_by(Departure::id.desc())
        .limit(50)
        .get()
        .await?
        .into_iter()
        .find(|other| !other.costs.is_empty()))
}

/// Replace the list. It can change even after the trip, because bills often come later.
pub async fn save(actor: &User, departure_id: u64, costs: Vec<Cost>) -> laravel::Result<()> {
    atomically(async || {
        let mut departure = lock(departure_id).await?;
        let (before, after) = (words(&departure.costs), words(&costs));

        if before == after {
            return Ok(());
        }

        update!(departure { costs: costs }).await?;

        audit::changed(
            Some(actor),
            AuditAction::CostsChanged,
            &departure,
            Some(json!({ "costs": before })),
            json!({ "costs": after }),
        )
        .await
    })
    .await
}

fn words(costs: &[Cost]) -> Vec<String> {
    costs
        .iter()
        .map(|cost| {
            let per = match cost.per {
                CostPer::Trip => "",
                CostPer::Guest => " for each guest",
            };

            format!("{}: {}{per}", cost.name, pesos(cost.centavos))
        })
        .collect()
}
