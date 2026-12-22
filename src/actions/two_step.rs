//! Codes from an authenticator app, as RFC 6238 describes them: six digits that change every 30 seconds.

use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::RememberToken;
use laravel::crypt::Encrypted;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use qrcode::QrCode;
use qrcode::render::svg;
use sha1::Sha1;

use crate::actions::audit;
use crate::models::{AuditAction, User};
use crate::readable_code;

const STEP_SECONDS: i64 = 30;
const RECOVERY_CODES: usize = 8;
const RECOVERY_CODE_LENGTH: usize = 10;

pub fn new_secret() -> String {
    // 25 random letters make 40 letters in the form an app accepts, with nothing left over...
    laravel::str::random(25)
}

/// The secret as a person types it into an app that can't scan.
pub fn setup_key(secret: &str) -> String {
    const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut key = String::new();

    for group in secret.as_bytes().chunks(5) {
        let bits = group.iter().fold(0_u64, |bits, byte| bits << 8 | u64::from(*byte)) << (8 * (5 - group.len()));
        let letters = (group.len() * 8).div_ceil(5);

        for position in 0..letters {
            let index = (bits >> (35 - 5 * position)) & 31;
            key.push(LETTERS[index as usize].into());
        }
    }

    key
}

/// A picture of the setup key for an app to scan.
pub fn qr_code(secret: &str, site: &str, email: &str) -> laravel::Result<String> {
    let site = percent_encoded(site);
    let address = format!(
        "otpauth://totp/{site}:{}?secret={}&issuer={site}",
        percent_encoded(email),
        setup_key(secret)
    );

    Ok(QrCode::new(address)
        .map_err(|error| laravel::Error::msg(format!("no QR code: {error}")))?
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .build())
}

/// Company names and email addresses may hold letters that mean something else in an address.
fn percent_encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The code an app shows during a 30-second step.
pub fn code_at(secret: &str, step: i64) -> laravel::Result<String> {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret.as_bytes())?;
    mac.update(&step.to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let start = usize::from(hash[19] & 15);
    let number = u32::from_be_bytes([hash[start] & 127, hash[start + 1], hash[start + 2], hash[start + 3]]);

    Ok(format!("{:06}", number % 1_000_000))
}

pub fn step_at(moment: Timestamp) -> i64 {
    moment.as_second() / STEP_SECONDS
}

/// The step this code belongs to, if it is a recent one that wasn't used. A clock may be one step off.
fn matching_step(secret: &str, code: &str, used: Option<i64>) -> laravel::Result<Option<i64>> {
    let now = step_at(laravel::now().timestamp());

    for step in now - 1..=now + 1 {
        if used.is_none_or(|used| step > used) && code_at(secret, step)? == code {
            return Ok(Some(step));
        }
    }

    Ok(None)
}

/// Turn it on after a first correct code, and return the recovery codes. Every other device is signed out, because
/// those sessions began without a code.
pub async fn enable(user_id: u64, secret: &str, code: &str) -> laravel::Result<(User, Vec<String>)> {
    db::transaction(async |_| {
        let mut user = lock(user_id).await?;

        if user.has_two_step() {
            invalid!(code => "Two-step sign-in is already on.");
        }

        let Some(step) = matching_step(secret, &digits(code), None)? else {
            invalid!(code => "That code isn't right. Check that your phone's clock is correct and try the next code.");
        };
        let codes = new_recovery_codes();

        update!(user {
            two_step_secret: secret,
            two_step_confirmed_at: laravel::now(),
            two_step_used: step,
            recovery_codes: codes.clone(),
            access_version += 1,
            remember_token: None::<RememberToken>,
        })
        .await?;
        audit::access(AuditAction::TwoStepEnabled, Some(&user), &user.email).await?;

        Ok((user, codes))
    })
    .await
}

/// Use up a code from the app or a recovery code. Returns nothing when it is wrong or was used before.
pub async fn redeem(user_id: u64, code: &str) -> laravel::Result<Option<User>> {
    db::transaction(async |_| {
        let mut user = lock(user_id).await?;
        let Some(secret) = user.two_step_secret.clone() else {
            return Ok(None);
        };

        if let Some(step) = matching_step(&secret, &digits(code), user.two_step_used)? {
            update!(user { two_step_used: step }).await?;

            return Ok(Some(user));
        }

        let typed: String = code
            .to_uppercase()
            .chars()
            .filter(|letter| letter.is_ascii_alphanumeric())
            .collect();
        let mut codes = remaining_codes(&user);
        let Some(position) = codes.iter().position(|code| *code == typed) else {
            return Ok(None);
        };
        codes.remove(position);
        update!(user { recovery_codes: codes }).await?;
        audit::access(AuditAction::RecoveryCodeUsed, Some(&user), &user.email).await?;

        Ok(Some(user))
    })
    .await
}

/// Replace the recovery codes, so the old ones stop working.
pub async fn renew_recovery_codes(user_id: u64) -> laravel::Result<Vec<String>> {
    db::transaction(async |_| {
        let mut user = lock(user_id).await?;
        laravel::abort_unless(user.has_two_step(), 404)?;

        let codes = new_recovery_codes();
        update!(user {
            recovery_codes: codes.clone()
        })
        .await?;
        audit::access(AuditAction::RecoveryCodesRenewed, Some(&user), &user.email).await?;

        Ok(codes)
    })
    .await
}

/// Turn off your own. People whose role needs it can't.
pub async fn disable(user_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut user = lock(user_id).await?;

        if user.must_use_two_step() {
            invalid!(current_password => "Your role needs two-step sign-in, so it can't be turned off.");
        }

        clear(&mut user).await?;

        audit::access(AuditAction::TwoStepDisabled, Some(&user), &user.email).await
    })
    .await
}

/// Forget someone's app and recovery codes.
pub async fn clear(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_step_secret: None::<Encrypted<String>>,
        two_step_confirmed_at: None::<Timestamp>,
        two_step_used: None::<i64>,
        recovery_codes: None::<Encrypted<Vec<String>>>,
    })
    .await?;

    Ok(())
}

pub fn remaining_codes(user: &User) -> Vec<String> {
    user.recovery_codes
        .as_ref()
        .map(|codes| codes.to_vec())
        .unwrap_or_default()
}

fn new_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODES)
        .map(|_| readable_code::generate(RECOVERY_CODE_LENGTH))
        .collect()
}

/// Apps show "123 456", and people type the space.
fn digits(code: &str) -> String {
    code.chars().filter(|letter| !letter.is_whitespace()).collect()
}

async fn lock(id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}
