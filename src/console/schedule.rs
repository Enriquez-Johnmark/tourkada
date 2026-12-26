use laravel::schedule::{self, Schedule};

use crate::jobs::{
    AskForReviews, CheckDepartures, DeleteOldGuestDetails, FetchExchangeRates, FollowOnlinePayments,
    ForgetOldDemonstrations, ForgetUnansweredNews, ForgetUnpaidVouchers, MatchAllPayments, OfferFreeSeats,
    SendReminders,
};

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
    schedule
        .job(AskForReviews)
        .hourly()
        .between(DAYTIME.0, DAYTIME.1)
        .without_overlapping()
        .on_one_runner();
    // At any hour, because someone else can take the seats meanwhile...
    schedule
        .job(OfferFreeSeats)
        .every_five_minutes()
        .without_overlapping()
        .on_one_runner();
    // Many guests pay in their e-wallet's app and never come back to the site...
    schedule
        .job(FollowOnlinePayments)
        .every_five_minutes()
        .without_overlapping()
        .on_one_runner();
    // Early in the morning there, so the office finds the result when it opens...
    schedule
        .job(MatchAllPayments)
        .daily_at("20:45")
        .without_overlapping()
        .on_one_runner();
    // The bank sets new ones each afternoon, and a new server has none...
    schedule
        .job(FetchExchangeRates)
        .every_two_hours()
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(DeleteOldGuestDetails)
        .daily_at("18:20")
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(ForgetUnansweredNews)
        .daily_at("18:30")
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(ForgetUnpaidVouchers)
        .daily_at("18:32")
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(ForgetOldDemonstrations)
        .daily_at("18:35")
        .without_overlapping()
        .on_one_runner();
    // A failed job can hold the address of an email it couldn't send...
    schedule
        .command("queue:flush --hours=336")
        .daily_at("18:40")
        .on_one_runner();
}
