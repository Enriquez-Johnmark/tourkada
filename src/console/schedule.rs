use laravel::schedule::{self, Schedule};

use crate::jobs::{CheckDepartures, SendReminders};

/// From 8 in the morning to 7 in the evening in the Philippines. The scheduler counts in UTC.
const DAYTIME: (&str, &str) = ("00:00", "10:59");

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .job(SendReminders)
        .hourly()
        .between(DAYTIME.0, DAYTIME.1)
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(CheckDepartures)
        .hourly()
        .between(DAYTIME.0, DAYTIME.1)
        .without_overlapping()
        .on_one_runner();
}
