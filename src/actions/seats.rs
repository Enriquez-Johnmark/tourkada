use std::collections::HashMap;

use laravel::db;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::boats;
use crate::models::Departure;

/// Seats of a departure that nobody else can have now. A hold that ran out counts for nothing, even if it was never
/// cleaned up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Taken {
    pub confirmed: i64,
    pub held: i64,
}

impl Taken {
    pub fn total(self) -> i64 {
        self.confirmed + self.held
    }
}

/// Count the taken seats of these departures. One without any is missing from the answer.
///
/// Guests who are asked to move here have a seat held until they answer, on top of the one they have now.
pub async fn taken(departure_ids: &[u64]) -> laravel::Result<HashMap<u64, Taken>> {
    if departure_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let now = laravel::now().timestamp();
    let rows = db::query!(
        "SELECT places.departure_id,
                count(*) FILTER (WHERE guests.confirmed_at IS NOT NULL AND NOT places.is_asked) AS confirmed,
                count(*) FILTER (WHERE guests.confirmed_at IS NULL OR places.is_asked) AS held
         FROM (
             SELECT id AS booking_id, departure_id, false AS is_asked FROM bookings
             UNION ALL
             SELECT date_change_answers.booking_id, date_changes.new_departure_id, true
             FROM date_change_answers JOIN date_changes ON date_changes.id = date_change_answers.date_change_id
             WHERE date_change_answers.answer = 'waiting'
         ) places
         JOIN guests ON guests.booking_id = places.booking_id
         WHERE places.departure_id IN ({...departure_ids})
           AND guests.cancelled_at IS NULL
           AND (guests.confirmed_at IS NOT NULL OR guests.held_until > {now})
         GROUP BY places.departure_id"
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| {
            Ok((
                row.try_get::<i64>("departure_id")?.try_into()?,
                Taken {
                    confirmed: row.try_get("confirmed")?,
                    held: row.try_get("held")?,
                },
            ))
        })
        .collect()
}

pub async fn taken_on(departure: &Departure) -> laravel::Result<Taken> {
    Ok(taken(&[departure.id]).await?.remove(&departure.id).unwrap_or_default())
}

/// Make sure `count` more seats fit. Going over the capacity needs a reason, which is returned only when it was needed.
///
/// Lock the departure first and keep the lock until the seats are saved, or two people can take the same seat.
pub async fn reserve<'a>(
    departure: &Departure,
    count: usize,
    over_capacity_reason: Option<&'a str>,
) -> laravel::Result<Option<&'a str>> {
    // Even without new seats, because a hold can run out at this very moment...
    boats::claim(departure).await?;
    let left = i64::from(departure.capacity) - taken_on(departure).await?.total();

    if count == 0 || i64::try_from(count)? <= left {
        return Ok(None);
    }

    if over_capacity_reason.is_none() {
        invalid!(seats => match left {
            i64::MIN..=0 => "This departure is full.".to_owned(),
            1 => "Only one seat is left.".to_owned(),
            _ => format!("Only {left} seats are left."),
        });
    }

    Ok(over_capacity_reason)
}
