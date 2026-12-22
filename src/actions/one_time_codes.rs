use laravel::cache;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::readable_code;

pub const MINUTES: i64 = 10;
pub const WRONG: &str = "That code isn't right. Check the newest email from us.";
const TRIES: u32 = 5;
const CODES_PER_HOUR: u32 = 5;

/// The code that opens one record now. It has one at a time, whichever browser asked for it.
#[derive(Serialize, Deserialize)]
struct Current {
    code: String,
    /// Its tries are counted under this name.
    id: String,
    /// Where it was sent.
    email: String,
}

/// Make a new code to send to this address. The earlier one stops working. `subject` names the record, such as
/// `booking:12`.
pub async fn issue(subject: &str, email: &str) -> laravel::Result<String> {
    if rate_limit::attempt(
        &format!("one-time-codes:{subject}"),
        Limit::per(CODES_PER_HOUR, 1.hour()),
    )
    .await?
    .is_err()
    {
        invalid!(code => "We sent several codes already. Use the newest one, or try again in an hour.");
    }

    let code = readable_code::digits(6);
    let current = Current {
        code: code.clone(),
        id: laravel::str::random(20),
        email: email.to_owned(),
    };
    cache::put(&key(subject), &current, MINUTES.minutes()).await?;

    Ok(code)
}

/// Check a code and use it up. `email` is the record's address now, because a code that went to an earlier one proves
/// nothing.
pub async fn redeem(subject: &str, email: Option<&str>, code: &str) -> laravel::Result<()> {
    const EXPIRED: &str = "This code doesn't work any more. Ask for a new one.";

    let Some(current) = cache::get::<Current>(&key(subject))
        .await?
        .filter(|current| email == Some(&current.email))
    else {
        invalid!(code => EXPIRED);
    };

    if rate_limit::attempt(
        &format!("one-time-code-tries:{}", current.id),
        // A shorter time would give tries back while the code still works...
        Limit::per(TRIES, 24.hours()),
    )
    .await?
    .is_err()
    {
        invalid!(code => EXPIRED);
    }

    let typed: String = code.chars().filter(|letter| !letter.is_whitespace()).collect();

    if typed != current.code {
        invalid!(code => WRONG);
    }

    cache::forget(&key(subject)).await?;

    Ok(())
}

fn key(subject: &str) -> String {
    format!("one-time-code:{subject}")
}
