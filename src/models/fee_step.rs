use serde::Serialize;

/// One row of a cancellation fee table: cancelling this many days before the trip, or more, costs this share of the
/// price. The row for 0 days also covers a no-show.
#[laravel::input]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FeeStep {
    #[validate(required, between(0, 365), label = "days")]
    pub days_before: i32,
    #[validate(required, between(0, 100), label = "fee")]
    pub percent: i32,
}

/// What a guest owes who cancels this many days before the trip. A centavo that can't be split is left out.
pub fn cancellation_fee(steps: &[FeeStep], non_refundable_centavos: i64, price_centavos: i64, days: i32) -> i64 {
    let percent = steps
        .iter()
        .filter(|step| days.max(0) >= step.days_before)
        .max_by_key(|step| step.days_before)
        .map_or(100, |step| step.percent);

    (price_centavos * i64::from(percent) / 100)
        .max(non_refundable_centavos)
        .min(price_centavos)
}

/// Free until this many days before a ride, and then the full price (D-146).
pub fn ride_fees(free_days: i32) -> Vec<FeeStep> {
    vec![
        FeeStep {
            days_before: free_days,
            percent: 0,
        },
        FeeStep {
            days_before: 0,
            percent: 100,
        },
    ]
}
