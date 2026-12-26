//! Comparing our records with the payment provider's. Money that only the provider has is counted by itself. Money that
//! went back there waits for the office, which may have written it down under another name.

use std::collections::{HashMap, HashSet};

use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::payments::{self, NewPayment};
use crate::actions::{atomically, audit, bookings, online_payments};
use crate::gateways::{self, Dispute, Held, Keys, Returned, Trouble};
use crate::jobs::MatchPayments;
use crate::mail::{StaffAlert, long_moment, pesos};
use crate::models::{
    AuditAction, Booking, Departure, DisputeStatus, GiftVoucher, GiftVoucherStatus, OnlinePayment, OnlinePaymentStatus,
    OnlineRefund, OnlineRefundStatus, Payment, PaymentAccount, PaymentDispute, PaymentKind, PaymentStatus, Provider,
    User,
};
use crate::tenancy::{self, Tenant};
use crate::{gateways::has_practice, philippine_time};

/// How far back we ask about payments.
const DAYS: i64 = 90;

/// Every day this long, and then every week, because most things happen soon.
const DAILY_DAYS: i64 = 7;

/// How far back someone who asks for it looks.
const ASKED_DAYS: i64 = 30;

/// Pages in one run, so a company with many never keeps the others waiting.
const AT_ONCE: u64 = 100;

/// After this many failures in a row it is the key or the provider, and not one payment.
const FAILURES: usize = 3;

/// A check that takes longer than this has failed.
const LONGEST_MINUTES: i64 = 10;

/// Someone can ask again after this.
const AGAIN_MINUTES: i64 = 5;

/// The office hears that the last day to answer is near.
const WARN_HOURS: i64 = 72;

/// What doesn't match for one payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Difference {
    /// This much went back to the guest, and isn't written down.
    Returned { amount_centavos: i64, is_lost: bool },
    /// Some of it went back, and the provider doesn't say how much.
    ReturnedSome,
    /// We counted it, and the provider doesn't have it.
    Missing,
}

pub struct Found {
    pub page: OnlinePayment,
    pub booking: Option<Booking>,
    pub voucher: Option<GiftVoucher>,
    pub difference: Difference,
}

/// Companies that have something to compare.
pub async fn is_needed() -> laravel::Result<bool> {
    Ok(!accounts().await?.is_empty())
}

/// The accounts whose keys we still have, the one in use first.
pub async fn accounts() -> laravel::Result<Vec<PaymentAccount>> {
    Ok(PaymentAccount::query()
        .filter(PaymentAccount::is_test.eq(false) & PaymentAccount::secret_key.is_not_null())
        .order_by(PaymentAccount::id.desc())
        .get()
        .await?
        .into_iter()
        .filter(|account| account.provider != Provider::Practice || has_practice())
        .collect())
}

/// Whether a check that someone asked for is still going on.
pub fn is_running(account: &PaymentAccount) -> bool {
    account.match_asked_at.is_some_and(|asked_at| {
        account.matched_at.is_none_or(|matched_at| matched_at < asked_at)
            && asked_at + LONGEST_MINUTES.minutes() > laravel::now().timestamp()
    })
}

/// A Manager wants to know now.
pub async fn ask() -> laravel::Result<()> {
    let company_id = tenancy::company().await?.id;

    atomically(async || {
        crate::actions::companies::lock(company_id).await?;
        let recently = laravel::now().timestamp() - AGAIN_MINUTES.minutes();
        let accounts = accounts().await?;

        if accounts.is_empty() {
            invalid!(status => "There is no account to compare with. Set up online payments first.");
        }

        if accounts
            .iter()
            .any(|account| account.match_asked_at.is_some_and(|asked_at| asked_at > recently))
        {
            invalid!(status => "We just checked. Try again in a few minutes.");
        }

        for mut account in accounts {
            update!(account {
                match_asked_at: laravel::now()
            })
            .await?;
        }

        MatchPayments { company_id }.dispatch().await?;

        Ok(())
    })
    .await
}

/// Ask about every payment whose turn it is. The requests are made outside a transaction, because there can be many.
pub async fn run(company_id: u64) -> laravel::Result<()> {
    let company = Tenant::Company(company_id);

    for account in tenancy::within(company, accounts).await? {
        let keys = Keys::from(&account);
        let pages = tenancy::within(company, async || due(&account).await).await?;
        let is_full = pages.len() as u64 == AT_ONCE;
        let (mut failed, mut in_a_row, mut has_answer) = (Vec::new(), 0, false);
        let mut problem = None;

        for page in pages {
            match gateways::look(&keys, &page.reference, &page.provider_reference).await {
                Ok(held) => {
                    (in_a_row, has_answer) = (0, true);
                    tenancy::within(company, async || note(page.id, held).await).await?;
                }
                Err(trouble) => {
                    in_a_row += 1;
                    failed.push(page.id);

                    if in_a_row == FAILURES || !has_answer {
                        problem = Some(trouble.text(account.provider));
                    }

                    if in_a_row == FAILURES {
                        break;
                    }
                }
            }
        }

        // One payment that the provider can't show never stops the others. It waits for its next turn...
        if has_answer && in_a_row < FAILURES {
            problem = None;

            for id in failed {
                tenancy::within(company, async || note(id, None).await).await?;
            }
        }

        let disputes = gateways::disputes(&keys).await;
        let has_more = is_full && problem.is_none();
        tenancy::within(company, async || {
            finish(account.id, problem, disputes, has_more).await?;

            if has_more {
                MatchPayments { company_id }.dispatch().await?;
            }

            Ok(())
        })
        .await?;
    }

    Ok(())
}

/// The payments whose turn it is, the newest first.
async fn due(account: &PaymentAccount) -> laravel::Result<Vec<OnlinePayment>> {
    let now = laravel::now().timestamp();
    let since = |days: i64| now - (days * 24).hours();
    let unseen = |before: Timestamp| OnlinePayment::seen_at.is_null() | OnlinePayment::seen_at.lt(before);
    let is_paid = || OnlinePayment::status.eq(OnlinePaymentStatus::Paid);
    let is_new = || OnlinePayment::created_at.gt(since(DAILY_DAYS));
    let mut turn = (is_new() & unseen(now - 20.hours()))
        | (is_paid() & OnlinePayment::created_at.gt(since(DAYS)) & unseen(now - ((DAILY_DAYS * 24) - 4).hours()));

    if let Some(asked_at) = account.match_asked_at.filter(|_| is_running(account)) {
        turn |= (is_new() | is_paid() & OnlinePayment::created_at.gt(since(ASKED_DAYS))) & unseen(asked_at);
    }

    OnlinePayment::query()
        .filter(
            OnlinePayment::payment_account_id.eq(account.id)
                & OnlinePayment::status.ne(OnlinePaymentStatus::Open)
                & (OnlinePayment::booking_id.is_not_null() | OnlinePayment::gift_voucher_id.is_not_null())
                & turn,
        )
        .order_by(OnlinePayment::id.desc())
        .limit(AT_ONCE)
        .get()
        .await
}

/// Write down what the provider has for a page. Nothing means that it doesn't say, so what we knew stays.
async fn note(id: u64, held: Option<Vec<Held>>) -> laravel::Result<()> {
    let page = OnlinePayment::query()
        .with(OnlinePayment::payment_account)
        .find_or_fail(id)
        .await?;

    // Money that came and went before we knew about it changes nothing...
    if page.status != OnlinePaymentStatus::Paid
        && let Some(one) = held
            .iter()
            .flatten()
            .find(|one| one.returned != Returned::Centavos(one.amount_centavos))
    {
        online_payments::count_found(&page, &one.id, one.amount_centavos).await?;
    }

    atomically(async || {
        let mut page = online_payments::lock(id).await?;

        let Some(held) = held else {
            return update!(page {
                seen_at: laravel::now()
            })
            .await
            .map(drop);
        };
        let returned = held.iter().map(|one| match one.returned {
            Returned::Centavos(centavos) => centavos,
            Returned::Unclear => 0,
        });

        update!(page {
            seen_at: laravel::now(),
            seen_centavos: held.iter().map(|one| one.amount_centavos).sum::<i64>(),
            payment_number: held.first().map(|one| one.id.as_str()),
            returned_centavos: returned.sum::<i64>(),
            returned_on: held.iter().filter_map(|one| one.returned_on).max(),
            is_return_unclear: held.iter().any(|one| one.returned == Returned::Unclear),
        })
        .await
        .map(drop)
    })
    .await
}

/// Write down how the check went, and what became of disputes.
async fn finish(
    account_id: u64,
    problem: Option<String>,
    disputes: Result<Vec<Dispute>, Trouble>,
    has_more: bool,
) -> laravel::Result<()> {
    let mut account = PaymentAccount::find_or_fail(account_id).await?;
    let hides_disputes = match disputes {
        Ok(disputes) => {
            for dispute in disputes {
                keep(&account, dispute).await?;
            }

            false
        }
        Err(trouble) => {
            laravel::report(laravel::Error::msg(format!(
                "disputes of payment account {account_id}: {trouble:?}"
            )));

            // It can still answer another time...
            matches!(trouble, Trouble::Refused(_)) || account.hides_disputes
        }
    };
    let matched_at = if has_more {
        account.matched_at
    } else {
        Some(laravel::now().timestamp())
    };

    update!(account {
        matched_at: matched_at,
        match_problem: problem,
        hides_disputes: hides_disputes,
    })
    .await?;

    warn().await
}

/// Keep what the provider says about a dispute, and tell the office what is new. Payments that have nothing to do with
/// Tourkada are left alone.
async fn keep(account: &PaymentAccount, told: Dispute) -> laravel::Result<()> {
    let Some(page) = OnlinePayment::query()
        .filter(
            OnlinePayment::payment_account_id.eq(account.id)
                & OnlinePayment::payment_number.eq(told.payment.as_str())
                & OnlinePayment::status.eq(OnlinePaymentStatus::Paid),
        )
        .first()
        .await?
    else {
        return Ok(());
    };

    atomically(async || {
        online_payments::lock(page.id).await?;
        let before = PaymentDispute::query()
            .filter(
                PaymentDispute::payment_account_id.eq(account.id)
                    & PaymentDispute::reference.eq(told.reference.as_str()),
            )
            .first()
            .await?;
        let known = before.as_ref().map(|dispute| dispute.status);
        let dispute = match before {
            Some(mut dispute) => {
                update!(dispute {
                    amount_centavos: told.amount_centavos,
                    reason: told.reason,
                    status: told.status,
                    answer_by: told.answer_by,
                })
                .await?;

                dispute
            }
            None => {
                create!(PaymentDispute {
                    payment_account_id: account.id,
                    online_payment_id: page.id,
                    reference: told.reference,
                    amount_centavos: told.amount_centavos,
                    reason: told.reason,
                    status: told.status,
                    opened_at: told.opened_at,
                    answer_by: told.answer_by,
                })
                .await?
            }
        };

        if known == Some(told.status) {
            return Ok(());
        }

        let amount = pesos(dispute.amount_centavos);
        let name = account.provider.name();

        match (known, told.status) {
            (_, DisputeStatus::NeedsAnswer) => {
                let until = match dispute.answer_by {
                    Some(moment) => format!("Answer before {}", long_moment(moment)?),
                    None => "Answer soon".to_owned(),
                };

                alert(
                    dispute,
                    "A guest disputes a card payment",
                    &format!("A guest asked their bank to take back {amount}. {until}, in your account at {name}, or the money is lost."),
                )
                .await
            }
            (None, DisputeStatus::UnderReview) => {
                alert(
                    dispute,
                    "A guest disputes a card payment",
                    &format!("A guest asked their bank to take back {amount}. The bank is looking at it, so you don't have to do anything now."),
                )
                .await
            }
            (_, DisputeStatus::Lost) => {
                alert(
                    dispute,
                    "You lost a dispute",
                    &format!("The bank gave {amount} back to the guest. Write it down, so your records are right."),
                )
                .await
            }
            (Some(_), DisputeStatus::Won) => {
                alert(
                    dispute,
                    "You won a dispute",
                    &format!("The bank decided for you, so {amount} stays yours. You don't have to do anything."),
                )
                .await
            }
            (Some(_), DisputeStatus::UnderReview) | (None, DisputeStatus::Won) => Ok(()),
        }
    })
    .await
}

/// Tell the office once more when the last day to answer is near.
async fn warn() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    for dispute in PaymentDispute::query()
        .filter(
            PaymentDispute::status.eq(DisputeStatus::NeedsAnswer)
                & PaymentDispute::warned_at.is_null()
                & PaymentDispute::answer_by.gt(now)
                & PaymentDispute::answer_by.le(now + WARN_HOURS.hours()),
        )
        .get()
        .await?
    {
        let Some(answer_by) = dispute.answer_by else {
            continue;
        };
        let text = format!(
            "A guest asked their bank to take back {}, and nobody answered yet. The last moment is {}.",
            pesos(dispute.amount_centavos),
            long_moment(answer_by)?
        );

        alert(dispute, "Answer a dispute now, or lose the money", &text).await?;
    }

    Ok(())
}

/// One email covers a dispute that is new and nearly too late.
async fn alert(mut dispute: PaymentDispute, subject: &str, text: &str) -> laravel::Result<()> {
    let is_near = dispute
        .answer_by
        .is_some_and(|answer_by| answer_by <= laravel::now().timestamp() + WARN_HOURS.hours());

    if dispute.status == DisputeStatus::NeedsAnswer && is_near {
        update!(dispute {
            warned_at: laravel::now()
        })
        .await?;
    }

    let Some(office) = tenancy::company().await?.contact_email else {
        return Ok(());
    };
    dispute.load(PaymentDispute::online_payment).await?;
    let item = (
        format!(
            "{}: {}",
            of_page(&dispute.online_payment).await?,
            pesos(dispute.amount_centavos)
        ),
        format!("/payments/disputes/{}", dispute.id),
    );

    mail::to(office.as_str())
        .queue(StaffAlert::about(subject, text, &[item]).await?)
        .await
}

/// The reference of the booking or the gift voucher that a page is for.
async fn of_page(page: &OnlinePayment) -> laravel::Result<String> {
    if let Some(id) = page.booking_id {
        return Ok(Booking::find_or_fail(id).await?.reference);
    }

    Ok(match page.gift_voucher_id {
        Some(id) => GiftVoucher::find_or_fail(id).await?.reference,
        None => page.reference.clone(),
    })
}

/// Everything that doesn't match and that nobody dealt with, the oldest first.
pub async fn differences() -> laravel::Result<Vec<Found>> {
    of_pages(None).await
}

/// How many things the office has to look at: differences, and disputes that wait for an answer.
pub async fn to_do() -> laravel::Result<u64> {
    if !PaymentAccount::query()
        .filter(PaymentAccount::is_test.eq(false))
        .exists()
        .await?
    {
        return Ok(0);
    }

    let disputes = PaymentDispute::query()
        .filter(PaymentDispute::status.eq(DisputeStatus::NeedsAnswer))
        .count()
        .await?;

    Ok(disputes + differences().await?.len() as u64)
}

/// Whether something about the online payments of a booking doesn't match.
pub async fn is_off(booking_id: u64) -> laravel::Result<bool> {
    Ok(!of_pages(Some(booking_id)).await?.is_empty())
}

/// Every dispute, those that wait for an answer first and then the newest.
pub async fn disputes(at_most: u64) -> laravel::Result<Vec<PaymentDispute>> {
    let mut disputes = PaymentDispute::query()
        .with((
            PaymentDispute::payment_account,
            PaymentDispute::online_payment.with((
                OnlinePayment::booking.with(Booking::guests),
                OnlinePayment::gift_voucher,
            )),
        ))
        .order_by(PaymentDispute::opened_at.desc())
        .order_by(PaymentDispute::id.desc())
        .limit(at_most)
        .get()
        .await?;
    disputes.sort_by_key(|dispute| match dispute.status {
        DisputeStatus::NeedsAnswer => 0,
        DisputeStatus::UnderReview => 1,
        DisputeStatus::Won | DisputeStatus::Lost => 2,
    });

    Ok(disputes)
}

/// The difference of each page, or of the pages of one booking.
async fn of_pages(booking_id: Option<u64>) -> laravel::Result<Vec<Found>> {
    let lost = PaymentDispute::query()
        .filter(PaymentDispute::status.eq(DisputeStatus::Lost))
        .get()
        .await?;
    let lost_ids: Vec<u64> = lost.iter().map(|dispute| dispute.online_payment_id).collect();
    let mut query = OnlinePayment::query().with(OnlinePayment::payment_account).filter(
        OnlinePayment::status.eq(OnlinePaymentStatus::Paid)
            & (OnlinePayment::returned_centavos.gt(0)
                | OnlinePayment::is_return_unclear.eq(true)
                | OnlinePayment::seen_centavos.eq(0)
                | OnlinePayment::id.is_in(lost_ids)),
    );

    if let Some(id) = booking_id {
        query = query.filter(OnlinePayment::booking_id.eq(id));
    }

    let pages = query.order_by(OnlinePayment::id.asc()).get().await?;
    let booking_ids: HashSet<u64> = pages.iter().filter_map(|page| page.booking_id).collect();
    let voucher_ids: HashSet<u64> = pages.iter().filter_map(|page| page.gift_voucher_id).collect();
    let bookings: HashMap<u64, Booking> = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(Booking::id.is_in(booking_ids.iter().copied().collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|booking| (booking.id, booking))
        .collect();
    let vouchers: HashMap<u64, GiftVoucher> = GiftVoucher::query()
        .filter(GiftVoucher::id.is_in(voucher_ids.into_iter().collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|voucher| (voucher.id, voucher))
        .collect();
    // Refunds that we asked for ourselves count a moment later than the provider makes them...
    let leaving = OnlineRefund::query()
        .filter(
            OnlineRefund::booking_id.is_in(booking_ids.into_iter().collect::<Vec<_>>())
                & OnlineRefund::status.is_in([OnlineRefundStatus::Asked, OnlineRefundStatus::Sent]),
        )
        .get()
        .await?;
    let mut written: HashMap<(u64, Provider), i64> = HashMap::new();
    let mut found = Vec::new();

    for page in pages {
        let lost: i64 = lost
            .iter()
            .filter(|dispute| dispute.online_payment_id == page.id)
            .map(|dispute| dispute.amount_centavos)
            .sum();
        let returned = (page.returned_centavos + lost).min(page.amount_centavos);
        let booking = page.booking_id.and_then(|id| bookings.get(&id));
        let voucher = page.gift_voucher_id.and_then(|id| vouchers.get(&id));
        let provider = page.payment_account.provider;
        let is_left = page.left_reason.is_some();
        let difference = if let Some(booking) = booking {
            let written = written.entry((booking.id, provider)).or_insert_with(|| {
                refunds(booking, provider)
                    .map(|refund| refund.amount_centavos)
                    .sum::<i64>()
                    + leaving
                        .iter()
                        .filter(|refund| refund.booking_id == booking.id)
                        .map(|refund| refund.amount_centavos)
                        .sum::<i64>()
            });
            let has_refund = *written > 0;
            let covered = returned.min(*written);
            *written -= covered;

            compare(&page, returned - covered, lost > 0, is_left, has_refund)
        } else {
            let is_written = voucher.is_some_and(|voucher| voucher.status == GiftVoucherStatus::Returned);

            compare(
                &page,
                if is_written { 0 } else { returned },
                lost > 0,
                is_left,
                is_written,
            )
        };

        if let Some(difference) = difference {
            found.push(Found {
                booking: booking.cloned(),
                voucher: voucher.cloned(),
                page,
                difference,
            });
        }
    }

    Ok(found)
}

fn compare(
    page: &OnlinePayment,
    open_centavos: i64,
    is_lost: bool,
    is_left: bool,
    has_refund: bool,
) -> Option<Difference> {
    let amount_centavos = open_centavos - page.left_centavos;

    if amount_centavos > 0 {
        Some(Difference::Returned {
            amount_centavos,
            is_lost,
        })
    } else if page.is_return_unclear && !has_refund && !is_left {
        Some(Difference::ReturnedSome)
    } else if page.seen_centavos == Some(0) && !is_left {
        Some(Difference::Missing)
    } else {
        None
    }
}

/// Refunds of a booking that are written down under the name of this provider. Needs the payments.
fn refunds(booking: &Booking, provider: Provider) -> impl Iterator<Item = &Payment> {
    booking.payments.iter().filter(move |payment| {
        payment.kind == PaymentKind::Refund
            && payment.status == PaymentStatus::Accepted
            && payment.way == provider.way()
    })
}

/// Write down as a refund what went back at the provider. The amount is what the page showed, so nobody writes down
/// something that changed meanwhile, or twice.
pub async fn write_down(actor: &User, page_id: u64, amount_centavos: i64) -> laravel::Result<()> {
    let page = OnlinePayment::query()
        .with(OnlinePayment::payment_account)
        .find_or_fail(page_id)
        .await?;
    let Some(booking_id) = page.booking_id else {
        invalid!(status => "Open the gift voucher, and give the money back there.");
    };

    atomically(async || {
        bookings::lock(booking_id).await?;
        let difference = difference(booking_id, page_id).await?;
        let is_lost = match difference {
            Some(Difference::Returned {
                amount_centavos: open,
                is_lost,
            }) if open == amount_centavos => is_lost,
            Some(Difference::ReturnedSome) if amount_centavos <= page.amount_centavos => false,
            Some(Difference::ReturnedSome) => {
                invalid!(amount_centavos => format!("The guest paid {}.", pesos(page.amount_centavos)))
            }
            _ => invalid!(status => "This changed meanwhile. Look at it again."),
        };
        let new = NewPayment {
            way: page.payment_account.provider.way(),
            amount_centavos,
            paid_on: page.returned_on.map_or_else(philippine_time::today, Ok)?,
            reference: None,
            proof: None,
        };

        if is_lost {
            payments::write_down_loss(actor, booking_id, new).await
        } else {
            payments::refund(actor, booking_id, new).await
        }
    })
    .await
}

/// Leave a difference as it is. It comes back when more goes back to the guest.
pub async fn leave(actor: &User, page_id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let page = OnlinePayment::find_or_fail(page_id).await?;

        if let Some(booking_id) = page.booking_id {
            bookings::lock(booking_id).await?;
        }

        let mut page = online_payments::lock(page_id).await?;
        let found = of_pages(page.booking_id)
            .await?
            .into_iter()
            .find(|found| found.page.id == page_id);
        let Some(found) = found else {
            invalid!(status => "This changed meanwhile. Look at it again.");
        };
        let more = match found.difference {
            Difference::Returned { amount_centavos, .. } => amount_centavos,
            Difference::ReturnedSome | Difference::Missing => 0,
        };

        update!(page {
            left_centavos: page.left_centavos + more,
            left_reason: reason,
            left_by: actor.name.as_str(),
        })
        .await?;
        audit(actor, AuditAction::DifferenceLeft, &found, Some(reason)).await
    })
    .await
}

async fn audit(actor: &User, action: AuditAction, found: &Found, reason: Option<&str>) -> laravel::Result<()> {
    let line = json!({ "way": found.page.payment_account.provider.way(), "reason": reason });

    if let Some(booking) = &found.booking {
        audit::changed(Some(actor), action, booking, None, line).await
    } else if let Some(voucher) = &found.voucher {
        audit::changed(Some(actor), action, voucher, None, line).await
    } else {
        Ok(())
    }
}

async fn difference(booking_id: u64, page_id: u64) -> laravel::Result<Option<Difference>> {
    Ok(of_pages(Some(booking_id))
        .await?
        .into_iter()
        .find(|found| found.page.id == page_id)
        .map(|found| found.difference))
}
