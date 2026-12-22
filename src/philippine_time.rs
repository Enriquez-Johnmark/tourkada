use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};

const TIME_ZONE: &str = "Asia/Manila";

/// Today's date in the Philippines, which is ahead of the server's until 8 in the morning there.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIME_ZONE)?.date())
}

/// The moment a Philippine clock shows this day and a time such as "08:00".
pub fn moment(day: Date, time: &str) -> laravel::Result<Timestamp> {
    let time = Time::strptime("%H:%M", time)?;

    Ok(day.to_datetime(time).in_tz(TIME_ZONE)?.timestamp())
}
