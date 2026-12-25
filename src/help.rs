//! Short help for the people who work with Tourkada. Each page of the portal links to the topic about it.

use serde::Serialize;

use crate::models::Role;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Topic {
    pub slug: &'static str,
    pub title: &'static str,
    #[serde(skip)]
    pub text: &'static str,
    /// The starts of the addresses it is about. A longer one wins.
    #[serde(skip)]
    addresses: &'static [&'static str],
    #[serde(skip)]
    readers: &'static [Role],
}

const OFFICE: &[Role] = &[Role::Admin, Role::Manager, Role::Support];
const ADMINS: &[Role] = &[Role::Admin];
const EVERYONE: &[Role] = &[
    Role::Admin,
    Role::Manager,
    Role::Support,
    Role::FieldStaff,
    Role::Agent,
    Role::PlatformAdmin,
];

macro_rules! topic {
    ($slug:literal, $title:literal, $readers:expr, $addresses:expr) => {
        Topic {
            slug: $slug,
            title: $title,
            text: include_str!(concat!("../resources/help/", $slug, ".md")),
            addresses: &$addresses,
            readers: $readers,
        }
    };
}

/// In the order that the list shows them.
pub const TOPICS: &[Topic] = &[
    topic!("setup", "Setting up your company", ADMINS, ["/setup"]),
    topic!(
        "companies",
        "Companies on Tourkada",
        &[Role::PlatformAdmin],
        ["/companies", "/demonstrations", "/notices", "/portal"]
    ),
    topic!(
        "trip",
        "On the day of the trip",
        &[Role::FieldStaff],
        ["/portal", "/departures", "/trip-reports", "/ticket-checks"]
    ),
    topic!(
        "agent",
        "Booking for your customers",
        &[Role::Agent],
        ["/portal", "/agent"]
    ),
    topic!("today", "Your day", OFFICE, ["/portal"]),
    topic!("bookings", "Bookings", OFFICE, ["/bookings"]),
    topic!("payments", "Payments", OFFICE, ["/payments", "/settings/payments"]),
    topic!("vouchers", "Gift vouchers", OFFICE, ["/vouchers"]),
    topic!(
        "invoices",
        "Receipts and invoices",
        OFFICE,
        ["/invoices", "/settings/tax"]
    ),
    topic!("customers", "Customers", OFFICE, ["/customers"]),
    topic!("messages", "Messages from customers", OFFICE, ["/messages"]),
    topic!(
        "departures",
        "Departures",
        OFFICE,
        [
            "/departures",
            "/schedules",
            "/blackout-dates",
            "/cancelled-days",
            "/trip-reports"
        ]
    ),
    topic!("trip-office", "Checking guests in", OFFICE, ["/ticket-checks"]),
    topic!(
        "vehicles",
        "Vans and boats",
        OFFICE,
        ["/vehicles", "/rides", "/ride-bookings"]
    ),
    topic!("packages", "Packages and prices", OFFICE, ["/packages"]),
    topic!("codes", "Codes and discounts", OFFICE, ["/affiliate-codes"]),
    topic!("emails", "Emails to guests", OFFICE, ["/emails", "/settings/email"]),
    topic!("reviews", "Reviews", OFFICE, ["/guest-reviews"]),
    topic!("blog", "Your blog", OFFICE, ["/posts"]),
    topic!("news", "News by email", OFFICE, ["/newsletters"]),
    topic!("reports", "Reports", OFFICE, ["/reports"]),
    topic!(
        "site",
        "Your booking site",
        ADMINS,
        ["/settings/site", "/settings/button"]
    ),
    topic!("staff", "Staff and roles", ADMINS, ["/staff"]),
    topic!("settings", "Settings", ADMINS, ["/settings"]),
    topic!(
        "data",
        "Your data",
        ADMINS,
        ["/settings/import", "/settings/export", "/settings/guest-details"]
    ),
    topic!(
        "audit",
        "The audit log",
        &[Role::Admin, Role::PlatformAdmin],
        ["/audit-log"]
    ),
    topic!("team", "The Tourkada team", &[Role::PlatformAdmin], ["/staff"]),
    topic!("account", "Your password and sign-in", EVERYONE, ["/account"]),
];

/// The topics that this person can use.
pub fn topics_for(role: Role) -> impl Iterator<Item = &'static Topic> {
    TOPICS.iter().filter(move |topic| topic.readers.contains(&role))
}

/// What to read about the page at this address.
pub fn about(path: &str, role: Role) -> Option<&'static Topic> {
    let length = |topic: &Topic| {
        topic
            .addresses
            .iter()
            .filter(|address| {
                path.strip_prefix(**address)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .map(|address| address.len())
            .max()
    };

    topics_for(role)
        .filter_map(|topic| length(topic).map(|length| (length, topic)))
        .max_by_key(|(length, _)| *length)
        .map(|(_, topic)| topic)
}
