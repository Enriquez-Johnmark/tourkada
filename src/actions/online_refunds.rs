//! Giving money back through the provider that took it. A provider hears about a refund once, before we know its answer
//! and never again after that. When no answer comes, we ask it what it did, and in the end a person has to look.

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::payments::{self, Money};
use crate::actions::{atomically, audit, bookings, office_alerts};
use crate::gateways::{self, GivenBack, Keys, NewRefund, Trouble};
use crate::jobs::SendOnlineRefund;
use crate::mail::pesos;
use crate::models::{
    AuditAction, Booking, Departure, GuestEmailKind, OnlineRefund, OnlineRefundStatus, Payment, PaymentAccount,
    PaymentKind, PaymentStatus, User,
};
use crate::tenancy::{self, Tenant};
use crate::{philippine_time, readable_code};

/// The least that a provider gives back.
pub const LEAST_CENTAVOS: i64 = 100;

/// After this long without a word from the provider, a person has to look.
const GIVE_UP_HOURS: i64 = 1;

/// A payment that can still go back, and how much of it.
struct Source {
    payment: Payment,
    account: PaymentAccount,
    left_centavos: i64,
}

/// The most that one refund can give back online for this booking, and through whom. Needs the payments.
pub async fn most(booking: &Booking) -> laravel::Result<Option<(i64, String)>> {
    let paid = paid_and_not_leaving(booking).await?;

    Ok(sources(booking)
        .await?
        .into_iter()
        .map(|source| {
            (
                source.left_centavos.min(paid),
                source.account.provider.name().to_owned(),
            )
        })
        .filter(|(most, _)| *most >= LEAST_CENTAVOS)
        .max_by_key(|(most, _)| *most))
}

/// What the office has to know: refunds on their way, and one that failed until money went back another way. Needs the
/// payments.
pub async fn to_show(booking: &Booking) -> laravel::Result<Vec<OnlineRefund>> {
    let returned_at = booking
        .payments
        .iter()
        .filter(|payment| payment.kind == PaymentKind::Refund)
        .map(|payment| payment.created_at)
        .max();
    let mut shown = unfinished(booking.id).await?;
    let newest = shown.first().map(|refund| refund.id);
    shown.retain(|refund| {
        refund.is_open()
            || (Some(refund.id) == newest && returned_at.is_none_or(|returned_at| returned_at < refund.updated_at))
    });

    Ok(shown)
}

/// The newest first.
async fn unfinished(booking_id: u64) -> laravel::Result<Vec<OnlineRefund>> {
    OnlineRefund::query()
        .filter(OnlineRefund::booking_id.eq(booking_id) & OnlineRefund::status.ne(OnlineRefundStatus::Done))
        .order_by(OnlineRefund::id.desc())
        .get()
        .await
}

/// Money of a booking that is on its way back, and isn't counted as a refund yet.
pub async fn leaving(booking_id: u64) -> laravel::Result<i64> {
    Ok(unfinished(booking_id)
        .await?
        .iter()
        .filter(|refund| refund.is_open())
        .map(|refund| refund.amount_centavos)
        .sum())
}

/// The office wants to give this much back the way it came.
pub async fn ask(actor: &User, booking_id: u64, amount_centavos: i64) -> laravel::Result<()> {
    atomically(async || {
        let (_, mut booking) = bookings::lock(booking_id).await?;
        booking.load((Booking::payments, Booking::departure)).await?;
        payments::refuse_large(actor, &booking, amount_centavos).await?;

        let paid = paid_and_not_leaving(&booking).await?;

        if amount_centavos > paid {
            invalid!(amount_centavos => format!("The guests paid {}, so you can't give back more.", pesos(paid)));
        }

        // The smallest payment that covers it, so a larger one stays whole for later...
        let sources = sources(&booking).await?;
        let largest = sources.iter().map(|source| source.left_centavos).max().unwrap_or(0);
        let Some(source) = sources
            .into_iter()
            .filter(|source| source.left_centavos >= amount_centavos)
            .min_by_key(|source| source.left_centavos)
        else {
            if largest == 0 {
                invalid!(amount_centavos => "Nothing can go back online now. Send the money yourself, then write it down.");
            }

            invalid!(amount_centavos => format!(
                "At most {} can go back at once, because that is what one payment has left.",
                pesos(largest)
            ));
        };

        let refund = create!(OnlineRefund {
            payment_account_id: source.account.id,
            booking_id: booking.id,
            payment_id: source.payment.id,
            reference: format!("{}-R{}", booking.reference, readable_code::generate(12)),
            amount_centavos: amount_centavos,
            status: OnlineRefundStatus::Asked,
            asked_by: actor.name.as_str(),
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::RefundAsked,
            &booking,
            None,
            json!({ "way": source.payment.way, "amount_centavos": amount_centavos }),
        )
        .await?;

        SendOnlineRefund {
            company_id: tenancy::company().await?.id,
            online_refund_id: refund.id,
        }
        .dispatch()
        .await?;

        Ok(())
    })
    .await
}

/// Tell the provider, unless somebody did already. The request itself is made outside a transaction, after we wrote down
/// that we make it, so a crash in between can never send the money twice.
pub async fn send(company_id: u64, id: u64) -> laravel::Result<()> {
    let company = Tenant::Company(company_id);
    let Some((keys, new)) = tenancy::within(company, async || start(id).await).await? else {
        return Ok(());
    };
    let answer = gateways::refund(&keys, &new).await;

    tenancy::within(company, async || match answer {
        Ok(given) => settle(id, given).await,
        Err(Trouble::Refused(text)) => {
            let text = format!("{} says: {text}", keys.provider.name());

            fail(id, &text).await
        }
        // It may have heard us. We ask later, and never send it again...
        Err(trouble) => {
            report(&new.reference, &trouble);

            Ok(())
        }
    })
    .await
}

/// Refunds that wait for the provider.
pub async fn waiting() -> laravel::Result<Vec<u64>> {
    Ok(OnlineRefund::query()
        .filter(OnlineRefund::status.is_in([OnlineRefundStatus::Asked, OnlineRefundStatus::Sent]))
        .order_by(OnlineRefund::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|refund| refund.id)
        .collect())
}

/// Ask what became of a refund. Safe to run any number of times.
pub async fn follow(company_id: u64, id: u64) -> laravel::Result<()> {
    let company = Tenant::Company(company_id);
    let refund = tenancy::within(company, async || {
        OnlineRefund::query()
            .with((OnlineRefund::payment_account, OnlineRefund::payment))
            .find_or_fail(id)
            .await
    })
    .await?;

    if refund.status == OnlineRefundStatus::Asked {
        return send(company_id, id).await;
    }

    if refund.status != OnlineRefundStatus::Sent {
        return Ok(());
    }

    let keys = Keys::from(&*refund.payment_account);
    let answer = match &refund.provider_reference {
        Some(number) => gateways::ask_refund(&keys, number).await.map(Some),
        None => {
            let payment = refund.payment.reference.as_deref().unwrap_or_default();

            gateways::find_refund(&keys, payment, &refund.reference).await
        }
    };
    let is_late = refund
        .sent_at
        .is_some_and(|sent_at| sent_at + GIVE_UP_HOURS.hours() < laravel::now().timestamp());

    tenancy::within(company, async || match answer {
        Ok(Some(given)) => settle(id, given).await,
        // It knows nothing about it, or doesn't say. Once it has a number, it can take days...
        _ if is_late && refund.provider_reference.is_none() => {
            let name = refund.payment_account.provider.name();

            fail(
                id,
                &format!(
                    "{name} didn't say whether it went back. Look there for {} before you try again.",
                    refund.reference
                ),
            )
            .await
        }
        Ok(None) => Ok(()),
        Err(trouble) => {
            report(&refund.reference, &trouble);

            Ok(())
        }
    })
    .await
}

/// Write down that the provider hears about it now. Answers nothing when that happened before.
async fn start(id: u64) -> laravel::Result<Option<(Keys, NewRefund)>> {
    atomically(async || {
        let mut refund = lock(id).await?;

        if refund.status != OnlineRefundStatus::Asked {
            return Ok(None);
        }

        update!(refund {
            status: OnlineRefundStatus::Sent,
            sent_at: laravel::now(),
        })
        .await?;
        refund
            .load((OnlineRefund::payment_account, OnlineRefund::payment))
            .await?;
        let new = NewRefund {
            reference: refund.reference.clone(),
            payment: refund.payment.reference.clone().unwrap_or_default(),
            amount_centavos: refund.amount_centavos,
        };

        Ok(Some((Keys::from(&*refund.payment_account), new)))
    })
    .await
}

/// What the provider says about it. The money counts as given back once, when the provider is done.
async fn settle(id: u64, given: GivenBack) -> laravel::Result<()> {
    match given {
        GivenBack::Done(number) => finish(id, &number).await,
        GivenBack::OnItsWay(number) => {
            atomically(async || {
                let mut refund = lock(id).await?;

                update!(refund {
                    provider_reference: number
                })
                .await
                .map(drop)
            })
            .await
        }
        GivenBack::Failed => fail(id, "The provider couldn't give the money back.").await,
    }
}

async fn finish(id: u64, number: &str) -> laravel::Result<()> {
    atomically(async || {
        // The booking comes first, as everywhere...
        let booking_id = OnlineRefund::find_or_fail(id).await?.booking_id;
        let (_, mut booking) = bookings::lock(booking_id).await?;
        let mut refund = lock(id).await?;

        if !refund.is_open() {
            return Ok(());
        }

        update!(refund {
            status: OnlineRefundStatus::Done,
            provider_reference: number,
        })
        .await?;
        refund.load(OnlineRefund::payment).await?;
        let way = refund.payment.way.clone();
        create!(Payment {
            booking_id: booking.id,
            kind: PaymentKind::Refund,
            status: PaymentStatus::Accepted,
            way: way.as_str(),
            amount_centavos: refund.amount_centavos,
            paid_on: philippine_time::today()?,
            reference: number,
            added_by: refund.asked_by.as_str(),
        })
        .await?;
        audit::changed(
            None,
            AuditAction::RefundRecorded,
            &booking,
            None,
            json!({ "way": way, "amount_centavos": refund.amount_centavos }),
        )
        .await?;

        booking
            .load((Booking::payments, Booking::departure.with(Departure::tour_package)))
            .await?;
        let email = NewEmail {
            kind: GuestEmailKind::Refund,
            subject: format!("Your money back for {}", booking.reference),
            message: format!(
                "We sent {} back the way you paid. Your bank or e-wallet can need some days to show it.",
                pesos(refund.amount_centavos)
            ),
            once_key: Some(format!("refund:{}", refund.id)),
        };
        guest_emails::queue(None, &booking, email).await?;

        Ok(())
    })
    .await
}

async fn fail(id: u64, problem: &str) -> laravel::Result<()> {
    atomically(async || {
        let mut refund = lock(id).await?;

        if !refund.is_open() {
            return Ok(());
        }

        update!(refund {
            status: OnlineRefundStatus::Failed,
            problem: problem,
        })
        .await?;
        let booking = Booking::query()
            .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
            .find_or_fail(refund.booking_id)
            .await?;

        office_alerts::send(
            &booking,
            &booking.departure,
            &format!("A refund for {} didn't work", booking.reference),
            &format!(
                "{} didn't go back to the guest. {problem}",
                pesos(refund.amount_centavos)
            ),
        )
        .await
    })
    .await
}

/// Online payments with money left in them, at an account that can still give it back.
async fn sources(booking: &Booking) -> laravel::Result<Vec<Source>> {
    let refunds = OnlineRefund::query()
        .filter(OnlineRefund::booking_id.eq(booking.id) & OnlineRefund::status.ne(OnlineRefundStatus::Failed))
        .get()
        .await?;
    let mut sources = Vec::new();

    for payment in &*booking.payments {
        let Some(account_id) = payment.payment_account_id else {
            continue;
        };
        let account = PaymentAccount::find_or_fail(account_id).await?;
        let of_payment = || refunds.iter().filter(|refund| refund.payment_id == payment.id);
        let gone: i64 = of_payment().map(|refund| refund.amount_centavos).sum();
        let left_centavos = payment.amount_centavos - gone;

        if left_centavos >= LEAST_CENTAVOS
            && payment.reference.is_some()
            && account.secret_key.is_some()
            && account.provider.gives_back()
            && !of_payment().any(OnlineRefund::is_open)
        {
            sources.push(Source {
                payment: payment.clone(),
                account,
                left_centavos,
            });
        }
    }

    Ok(sources)
}

async fn paid_and_not_leaving(booking: &Booking) -> laravel::Result<i64> {
    Ok(Money::of(booking)?.paid_centavos - leaving(booking.id).await?)
}

async fn lock(id: u64) -> laravel::Result<OnlineRefund> {
    OnlineRefund::query()
        .filter(OnlineRefund::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}

/// For whoever looks after the server. It has no key and nothing about the guest.
fn report(reference: &str, trouble: &Trouble) {
    laravel::report(laravel::Error::msg(format!("online refund {reference}: {trouble:?}")));
}
