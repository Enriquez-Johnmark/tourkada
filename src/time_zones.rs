//! Whose clock a trip follows. `scripts/time-zones.py` makes the list of each country's clocks.

use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};

use crate::philippine_time;

const ZONES: &str = include_str!("../resources/time-zones.txt");

/// The clocks of a country, such as "Asia/Tokyo". Large countries have several.
pub fn of(country: &str) -> Vec<&'static str> {
    all()
        .filter(|(code, _)| *code == country)
        .map(|(_, zone)| zone)
        .collect()
}

/// Each country with a clock, once for each of them.
pub fn all() -> impl Iterator<Item = (&'static str, &'static str)> {
    ZONES.lines().filter_map(|line| line.split_once(' '))
}

/// How people call it, such as "Tokyo time".
pub fn name(zone: &str) -> String {
    if zone == philippine_time::TIME_ZONE {
        return "Philippine time".to_owned();
    }

    format!("{} time", zone.rsplit('/').next().unwrap_or(zone).replace('_', " "))
}

/// Today's date on the calendar there.
pub fn today(zone: &str) -> laravel::Result<Date> {
    Ok(laravel::now().timestamp().in_tz(zone)?.date())
}

/// The moment a clock there shows this day and a time such as "08:00".
pub fn moment(zone: &str, day: Date, time: &str) -> laravel::Result<Timestamp> {
    let time = Time::strptime("%H:%M", time)?;

    Ok(day.to_datetime(time).in_tz(zone)?.timestamp())
}
