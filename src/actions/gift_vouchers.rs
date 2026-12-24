//! Gift vouchers. One works once the company has the money for it, and every peso on it pays once. What it pays for a
//! booking goes through `payments`, which locks the booking first and the voucher after it.

use laravel::context;
use laravel::db::{self, Json};
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::url;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::payments::{self, NewPayment};
use crate::actions::{atomically, audit, email_accounts, guest_details};
use crate::http::handlers::public;
use crate::mail::{GiftVoucherMail, StaffAlert, pesos};
use crate::models::{
    AuditAction, Company, GiftVoucher, GiftVoucherStatus, OnlinePayment, OnlinePaymentStatus, PaymentAccount,
    ReportPhoto, User,
};
use crate::{philippine_time, pictures, readable_code, tenancy};

/// What payments call it when a voucher pays for a booking.
pub const WAY: &str = "Gift voucher";

pub const LEAST_CENTAVOS: i64 = 50_000;
pub const MOST_CENTAVOS: i64 = 10_000_000;

/// An order that nobody pays is forgotten after this long.
const UNPAID_DAYS: i64 = 7;

const CODE_LENGTH: usize = 12;

pub struct NewVoucher {
    pub amount_centavos: i64,
    pub for_name: Option<String>,
    pub message: Option<String>,
    pub buyer_name: Option<String>,
    pub buyer_email: Option<String>,
}

/// Whether guests can buy one on the site now.
pub async fn are_on_sale(company: &Company) -> laravel::Result<bool> {
    Ok(company.sells_gift_vouchers && payments::takes().await?)
}

/// Whether something is left on any voucher, so its code has to work somewhere.
pub async fn are_in_use() -> laravel::Result<bool> {
    GiftVoucher::query()
        .filter(
            GiftVoucher::status.eq(GiftVoucherStatus::Active)
                & GiftVoucher::used_centavos.lt(GiftVoucher::amount_centavos),
        )
        .exists()
        .await
}

/// Someone wants one from the site. It works once it is paid.
pub async fn order(new: NewVoucher) -> laravel::Result<GiftVoucher> {
    atomically(async || {
        let voucher = create!(GiftVoucher {
            reference: reference(),
            code: readable_code::generate(CODE_LENGTH),
            status: GiftVoucherStatus::Unpaid,
            amount_centavos: new.amount_centavos,
            for_name: new.for_name,
            message: new.message,
            buyer_name: new.buyer_name,
            buyer_email: new.buyer_email,
        })
        .await?;
        write(None, AuditAction::GiftVoucherOrdered, &voucher).await?;
        email(&voucher, GiftVoucherMail::to_pay(&voucher).await?).await?;

        Ok(voucher)
    })
    .await
}

/// The office sells one and has the money already.
pub async fn sell(actor: &User, new: NewVoucher, payment: NewPayment) -> laravel::Result<GiftVoucher> {
    atomically(async || {
        payments::refuse_unknown_way(&payment.way).await?;
        refuse_other_days(payment.paid_on)?;
        let key = payment
            .reference
            .as_deref()
            .and_then(|text| payments::key(&payment.way, text));
        payments::refuse_used(&key, Some("payment_number")).await?;

        // Someone who presses the button twice sells one...
        let is_again = GiftVoucher::query()
            .filter(
                GiftVoucher::created_at.gt(laravel::now().timestamp() - 1.minute())
                    & GiftVoucher::added_by.eq(actor.name.as_str())
                    & GiftVoucher::amount_centavos.eq(new.amount_centavos)
                    & GiftVoucher::for_name.eq(new.for_name.clone())
                    & GiftVoucher::buyer_name.eq(new.buyer_name.clone()),
            )
            .exists()
            .await?;

        if is_again {
            invalid!(status => "You just sold this voucher. To sell another one like it, wait a minute.");
        }

        let voucher = create!(GiftVoucher {
            reference: reference(),
            code: readable_code::generate(CODE_LENGTH),
            status: GiftVoucherStatus::Active,
            amount_centavos: new.amount_centavos,
            for_name: new.for_name,
            message: new.message,
            buyer_name: new.buyer_name,
            buyer_email: new.buyer_email,
            way: payment.way,
            paid_on: payment.paid_on,
            payment_number: payment.reference,
            reference_key: key,
            added_by: actor.name.as_str(),
        })
        .await?;
        write(Some(actor), AuditAction::GiftVoucherSold, &voucher).await?;
        email(&voucher, GiftVoucherMail::ready(&voucher).await?).await?;

        Ok(voucher)
    })
    .await
}

/// The buyer shows that they sent the money. The office checks it.
pub async fn show_receipt(
    id: u64,
    way: String,
    paid_on: Date,
    number: Option<String>,
    proof: Option<ReportPhoto>,
) -> laravel::Result<()> {
    atomically(async || {
        let mut voucher = lock(id).await?;

        if voucher.status != GiftVoucherStatus::Unpaid {
            invalid!(status => "We have your receipt already.");
        }

        if !payments::ways().await?.iter().any(|known| known.name == way) {
            invalid!(way => "This way to pay just changed. Reload the page and choose again.");
        }

        if number.is_none() && proof.is_none() {
            invalid!(proof => "Add a picture of your receipt, or type its number.");
        }

        refuse_other_days(paid_on)?;
        let before = voucher.proof.as_ref().map(|proof| proof.files()).unwrap_or_default();
        let key = number.as_deref().and_then(|text| payments::key(&way, text));
        update!(voucher {
            status: GiftVoucherStatus::Waiting,
            way: way,
            paid_on: paid_on,
            payment_number: number,
            reference_key: key,
            proof: proof.map(Json),
            refusal_reason: None::<String>,
        })
        .await?;
        pictures::delete(before).await?;
        write(None, AuditAction::GiftVoucherPaymentSent, &voucher).await?;

        alert(
            &voucher,
            "A gift voucher to check",
            &format!(
                "Someone says they paid {} by {} for a gift voucher. Look for it in your account, then accept or \
                 refuse it. Its code works after that.",
                pesos(voucher.amount_centavos),
                voucher.way.as_deref().unwrap_or_default()
            ),
        )
        .await
    })
    .await
}

/// The money is there, so the code works from now on.
pub async fn accept(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut voucher = lock_waiting(id).await?;
        payments::refuse_used(&voucher.reference_key, None).await?;
        update!(voucher {
            status: GiftVoucherStatus::Active,
            checked_by: actor.name.as_str(),
            checked_at: laravel::now(),
        })
        .await?;
        write(Some(actor), AuditAction::GiftVoucherAccepted, &voucher).await?;

        email(&voucher, GiftVoucherMail::ready(&voucher).await?).await
    })
    .await
}

/// The money never came. The buyer hears why and can try again.
pub async fn refuse(actor: &User, id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let mut voucher = lock_waiting(id).await?;
        update!(voucher {
            status: GiftVoucherStatus::Unpaid,
            refusal_reason: reason,
            checked_by: actor.name.as_str(),
            checked_at: laravel::now(),
        })
        .await?;
        write(Some(actor), AuditAction::GiftVoucherRefused, &voucher).await?;

        email(&voucher, GiftVoucherMail::refused(&voucher, reason).await?).await
    })
    .await
}

/// The company's provider has the money. Answers whether nothing is left to sort out. Only `online_payments` calls
/// this, after it asked the provider and locked the voucher.
pub async fn receive(id: u64, account: &PaymentAccount, number: &str, amount_centavos: i64) -> laravel::Result<bool> {
    atomically(async || {
        let mut voucher = lock(id).await?;

        if voucher.is_paid() || voucher.amount_centavos != amount_centavos {
            return Ok(false);
        }

        let was_waiting = voucher.status == GiftVoucherStatus::Waiting;
        let provider = account.provider;
        update!(voucher {
            status: GiftVoucherStatus::Active,
            way: provider.way(),
            paid_on: philippine_time::today()?,
            payment_number: number,
            reference_key: payments::online_key(provider, number),
            refusal_reason: None::<String>,
            checked_by: provider.name(),
            checked_at: laravel::now(),
        })
        .await?;
        write(None, AuditAction::GiftVoucherPaid, &voucher).await?;
        email(&voucher, GiftVoucherMail::ready(&voucher).await?).await?;

        if !was_waiting {
            alert(
                &voucher,
                "You sold a gift voucher",
                &format!(
                    "Someone paid {} online for a gift voucher, and has it already. You don't have to do anything.",
                    pesos(voucher.amount_centavos)
                ),
            )
            .await?;
        }

        // Whoever also sent a receipt may have paid twice...
        Ok(!was_waiting)
    })
    .await
}

/// The voucher with this code, when it works. Anything else answers the same, so nobody learns which codes exist.
pub async fn with_code(code: &str) -> laravel::Result<Option<GiftVoucher>> {
    GiftVoucher::query()
        .filter(GiftVoucher::code.eq(tidy(code)) & GiftVoucher::status.eq(GiftVoucherStatus::Active))
        .first()
        .await
}

/// Take what a booking needs, or everything that is left. Only `payments` calls this, with the booking locked.
pub async fn take(code: &str, most_centavos: i64) -> laravel::Result<(GiftVoucher, i64)> {
    let Some(found) = with_code(code).await? else {
        invalid!(code => "We don't know this code. Check each letter and number.");
    };
    // Whoever used it at the same moment is done now, so read it again...
    let mut voucher = lock(found.id).await?;
    let left = voucher.left_centavos();

    if voucher.status != GiftVoucherStatus::Active || left == 0 {
        invalid!(code => "Nothing is left on this voucher.");
    }

    let amount = left.min(most_centavos);
    update!(voucher {
        used_centavos: voucher.used_centavos + amount
    })
    .await?;

    Ok((voucher, amount))
}

/// Give back what a booking took. Only `payments` calls this, with the booking locked.
pub async fn put_back(id: u64, amount_centavos: i64) -> laravel::Result<GiftVoucher> {
    let mut voucher = lock(id).await?;
    update!(voucher {
        used_centavos: voucher.used_centavos - amount_centavos
    })
    .await?;

    Ok(voucher)
}

/// Write down that the buyer got the money back. The code stops working.
pub async fn give_money_back(actor: &User, id: u64, way: &str, day: Date) -> laravel::Result<()> {
    atomically(async || {
        let mut voucher = lock(id).await?;

        if voucher.status != GiftVoucherStatus::Active {
            invalid!(status => "This voucher isn't in use, so there is nothing to give back.");
        }

        if voucher.used_centavos > 0 {
            invalid!(status => format!(
                "Part of this voucher is used, so the money can't go back. {} stays on it.",
                pesos(voucher.left_centavos())
            ));
        }

        if let Some(limit) = tenancy::company().await?.refund_limit_centavos
            && voucher.amount_centavos > limit
            && !actor.is_admin()
        {
            invalid!(status => format!("Only an Admin can give back more than {}.", pesos(limit)));
        }

        payments::refuse_unknown_way(way).await?;

        if day > philippine_time::today()? || voucher.paid_on.is_some_and(|paid_on| day < paid_on) {
            invalid!(returned_on => "Choose a day after it was sold, and not one to come.");
        }

        update!(voucher {
            status: GiftVoucherStatus::Returned,
            returned_way: way,
            returned_on: day,
            returned_by: actor.name.as_str(),
        })
        .await?;
        write(Some(actor), AuditAction::GiftVoucherReturned, &voucher).await?;

        email(&voucher, GiftVoucherMail::returned(&voucher).await?).await
    })
    .await
}

/// The buyer lost the email.
pub async fn send_again(actor: &User, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let voucher = lock(id).await?;

        if voucher.status != GiftVoucherStatus::Active || voucher.buyer_email.is_none() {
            invalid!(status => "This voucher can't be sent. It needs an email address and has to be paid.");
        }

        write(Some(actor), AuditAction::GiftVoucherEmailed, &voucher).await?;

        email(&voucher, GiftVoucherMail::ready(&voucher).await?).await
    })
    .await
}

/// Orders of the current company that nobody paid. One that may still be paid online waits.
pub async fn forget_unpaid() -> laravel::Result<()> {
    let old = GiftVoucher::query()
        .filter(
            GiftVoucher::status.eq(GiftVoucherStatus::Unpaid)
                & GiftVoucher::updated_at.lt(laravel::now().timestamp() - (24 * UNPAID_DAYS).hours()),
        )
        .order_by(GiftVoucher::id.asc())
        .get()
        .await?;

    for voucher in old {
        atomically(async || {
            let voucher = lock(voucher.id).await?;
            let is_open = OnlinePayment::query()
                .filter(
                    OnlinePayment::gift_voucher_id.eq(voucher.id) & OnlinePayment::status.eq(OnlinePaymentStatus::Open),
                )
                .exists()
                .await?;

            if is_open || voucher.status != GiftVoucherStatus::Unpaid {
                return Ok(());
            }

            let files = voucher.proof.as_ref().map(|proof| proof.files()).unwrap_or_default();
            voucher.delete().await?;

            pictures::delete(files).await
        })
        .await?;
    }

    Ok(())
}

/// Every voucher that this address bought.
pub async fn bought_by(address: &str) -> laravel::Result<Vec<GiftVoucher>> {
    GiftVoucher::query()
        .filter(db::Condition::from(db::raw!(
            "lower(gift_vouchers.buyer_email) = {address}"
        )))
        .order_by(GiftVoucher::id.asc())
        .get()
        .await
}

/// Vouchers that were used up or given back before this day, and still name someone.
pub async fn done_before(day: Date) -> laravel::Result<Vec<GiftVoucher>> {
    let start = philippine_time::moment(day, "00:00")?;

    GiftVoucher::query()
        .filter(
            GiftVoucher::updated_at.lt(start)
                & (GiftVoucher::status.eq(GiftVoucherStatus::Returned)
                    | GiftVoucher::used_centavos.eq(GiftVoucher::amount_centavos))
                & (GiftVoucher::buyer_email.is_not_null()
                    | GiftVoucher::buyer_name.is_not_null()
                    | GiftVoucher::for_name.is_not_null()
                    | GiftVoucher::message.is_not_null()
                    | GiftVoucher::proof.is_not_null()),
        )
        .order_by(GiftVoucher::id.asc())
        .get()
        .await
}

/// Remove who it is from and for. The money stays, and so does its code.
pub async fn forget(actor: Option<&User>, id: u64) -> laravel::Result<()> {
    atomically(async || {
        let mut voucher = lock(id).await?;
        let files = voucher.proof.as_ref().map(|proof| proof.files()).unwrap_or_default();
        let reason = voucher.refusal_reason.is_some().then_some(guest_details::DELETED);
        update!(voucher {
            for_name: None::<String>,
            message: None::<String>,
            buyer_name: None::<String>,
            buyer_email: None::<String>,
            payment_number: None::<String>,
            reference_key: None::<String>,
            proof: None::<Json<ReportPhoto>>,
            refusal_reason: reason,
        })
        .await?;
        pictures::delete(files).await?;

        audit::changed(actor, AuditAction::GuestDetailsDeleted, &voucher, None, json!({})).await
    })
    .await
}

/// The page of one voucher: how to pay for it, and later the voucher itself. Whoever has the link sees the code.
pub async fn link(voucher: &GiftVoucher) -> laravel::Result<String> {
    url::signed_route(
        public::my_gift_vouchers::show,
        (tenancy::company().await?.slug, voucher.id),
    )
}

/// The code, however someone types it.
pub fn tidy(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_uppercase()
}

/// Tell the office about one, without the names and the code, because email can be forwarded.
pub async fn alert(voucher: &GiftVoucher, subject: &str, text: &str) -> laravel::Result<()> {
    let Some(office) = tenancy::company().await?.contact_email else {
        return Ok(());
    };
    let item = (
        format!("{}: {}", voucher.reference, pesos(voucher.amount_centavos)),
        format!("/vouchers/{}", voucher.id),
    );

    mail::to(office.as_str())
        .queue(StaffAlert::about(subject, text, &[item]).await?)
        .await
}

pub async fn lock(id: u64) -> laravel::Result<GiftVoucher> {
    GiftVoucher::query()
        .filter(GiftVoucher::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn lock_waiting(id: u64) -> laravel::Result<GiftVoucher> {
    let voucher = lock(id).await?;

    if voucher.status != GiftVoucherStatus::Waiting {
        invalid!(status => "Someone already checked this payment.");
    }

    Ok(voucher)
}

async fn email(voucher: &GiftVoucher, email: GiftVoucherMail) -> laravel::Result<()> {
    match &voucher.buyer_email {
        Some(address) => email_accounts::queue(address.as_str(), email).await,
        None => Ok(()),
    }
}

async fn write(actor: Option<&User>, action: AuditAction, voucher: &GiftVoucher) -> laravel::Result<()> {
    if actor.is_none() {
        context::add_hidden(audit::CUSTOMER, true);
    }

    let line = json!({ "way": voucher.way, "amount_centavos": voucher.amount_centavos });

    audit::changed(actor, action, voucher, None, line).await
}

fn reference() -> String {
    format!("GV-{}", readable_code::generate(8))
}

fn refuse_other_days(day: Date) -> laravel::Result<()> {
    let today = philippine_time::today()?;

    if day > today {
        invalid!(paid_on => "This day hasn't come yet.");
    }

    if day < today - 1.year() {
        invalid!(paid_on => "This is more than a year ago.");
    }

    Ok(())
}
