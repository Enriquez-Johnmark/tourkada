use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};

pub const TIME_ZONE: &str = "Asia/Manila";

/// Today's date in the Philippines, which is ahead of the server's until 8 in the morning there.
pub fn today() -> laravel::Result<Date> {
    day_of(laravel::now().timestamp())
}

/// The day a Philippine calendar shows at this moment.
pub fn day_of(moment: Timestamp) -> laravel::Result<Date> {
    Ok(moment.in_tz(TIME_ZONE)?.date())
}

/// The moment a Philippine clock shows this day and a time such as "08:00".
pub fn moment(day: Date, time: &str) -> laravel::Result<Timestamp> {
    let time = Time::strptime("%H:%M", time)?;

    Ok(day.to_datetime(time).in_tz(TIME_ZONE)?.timestamp())
}
