//! Money for bookings. A payment counts only once somebody at the company has seen it arrive. Everything here locks the
//! departure and then the booking, so two people can't count one payment twice, or give away the seat it pays for.

use std::collections::BTreeMap;

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{SignedDuration, Timestamp, ToSpan};
use laravel::url;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::guest_emails::{self, NewEmail};
use crate::actions::{
    atomically, audit, boats, bookings, gift_vouchers, guest_details, office_alerts, online_payments, online_refunds,
};
use crate::http::handlers::public;
use crate::mail::{long_day, pesos};
use crate::models::{
    AuditAction, Booking, Departure, GiftVoucher, GiftVoucherStatus, Guest, GuestEmailKind, Payment, PaymentAccount,
    PaymentKind, PaymentStatus, PaymentWay, Provider, ReportPhoto, SeatState, User,
};
use crate::{philippine_time, pictures, tenancy};

/// How the office writes down money that someone handed over.
pub const CASH: &str = "Cash";

/// Seats stay held at least this long after a guest shows that they paid, so checking it never costs them the seat.
const CHECK_HOURS: i64 = 24;

/// More than this waits for the office first.
const MAX_WAITING: usize = 3;

/// Where a booking stands. It is always worked out, and never typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Money {
    /// Everything the guests owe: their prices, and the fees of those who cancelled.
    pub owed_centavos: i64,
    pub paid_centavos: i64,
    /// What guests say they paid, and nobody checked yet.
    pub waiting_centavos: i64,
    /// Less than nothing when the company owes them.
    pub left_centavos: i64,
    /// What to pay first, or now.
    pub due_now_centavos: i64,
    pub due_on: Date,
}

impl Money {
    /// Needs the guests, the payments and the departure.
    pub fn of(booking: &Booking) -> laravel::Result<Self> {
        let departs_on = booking.departure.departs_on;
        let mut owed = 0;

        for guest in &*booking.guests {
            // A seat that waits for its confirmation has to be paid too...
            owed += if guest.cancelled_at.is_none() && guest.no_show_at.is_none() {
                booking.price_of(guest)
            } else {
                booking.owed_by(guest, departs_on)?
            };
        }

        let sum = |status: PaymentStatus| -> i64 {
            booking
                .payments
                .iter()
                .filter(|payment| payment.status == status)
                .map(|payment| match payment.kind {
                    PaymentKind::Payment => payment.amount_centavos,
                    PaymentKind::Refund => -payment.amount_centavos,
                })
                .sum()
        };
        let paid = sum(PaymentStatus::Accepted);
        let left = owed - paid;
        let due_on = departs_on - i64::from(booking.balance_due_days).days();
        let due_now = if due_on <= philippine_time::today()? {
            left
        } else {
            left.min(booking.downpayment() - paid)
        };

        Ok(Self {
            owed_centavos: owed,
            paid_centavos: paid,
            waiting_centavos: sum(PaymentStatus::Waiting),
            left_centavos: left,
            due_now_centavos: due_now.max(0),
            due_on,
        })
    }

    /// When the rest has to be paid, as a sentence for the guest. Nothing when everything is paid.
    pub fn rest(&self, departure: &Departure) -> Option<String> {
        (self.left_centavos > 0).then(|| {
            let left = pesos(self.left_centavos);

            if self.due_on >= departure.departs_on {
                format!("{left} is left to pay. Pay it before the trip, or when you check in.")
            } else {
                format!("{left} is left to pay, by {}.", long_day(self.due_on))
            }
        })
    }
}

pub struct NewPayment {
    pub way: String,
    pub amount_centavos: i64,
    pub paid_on: Date,
    pub reference: Option<String>,
    pub proof: Option<ReportPhoto>,
}

/// Where guests can send money now, in the order the company added them.
pub async fn ways() -> laravel::Result<Vec<PaymentWay>> {
    PaymentWay::query()
        .filter(PaymentWay::retired_at.is_null())
        .order_by(PaymentWay::id.asc())
        .get()
        .await
}

/// Whether the site can say how to pay.
pub async fn takes() -> laravel::Result<bool> {
    let has_way = PaymentWay::query()
        .filter(PaymentWay::retired_at.is_null())
        .exists()
        .await?;

    Ok(has_way || online_payments::live().await?.is_some())
}

/// The providers the company used, for money that is sent back through them.
pub async fn online_ways() -> laravel::Result<Vec<String>> {
    let accounts = PaymentAccount::query()
        .filter(PaymentAccount::is_test.eq(false))
        .order_by(PaymentAccount::id.asc())
        .get()
        .await?;
    let mut ways: Vec<String> = accounts.iter().map(|account| account.provider.way()).collect();
    ways.sort();
    ways.dedup();

    Ok(ways)
}

/// How many payments somebody has to check, for bookings and for gift vouchers.
pub async fn to_check() -> laravel::Result<u64> {
    let for_bookings = Payment::query()
        .filter(Payment::status.eq(PaymentStatus::Waiting))
        .count()
        .await?;
    let for_vouchers = GiftVoucher::query()
        .filter(GiftVoucher::status.eq(GiftVoucherStatus::Waiting))
        .count()
        .await?;

    Ok(for_bookings + for_vouchers)
}

/// Where the guests of a booking see what to pay and how. Nothing when nothing is left, or while the company takes
/// neither money nor a gift voucher.
pub async fn link(booking: &Booking) -> laravel::Result<Option<String>> {
    if booking.state() == SeatState::Cancelled || Money::of(booking)?.left_centavos <= 0 {
        return Ok(None);
    }

    if !takes().await? && !gift_vouchers::are_in_use().await? {
        return Ok(None);
    }

    Ok(Some(url::signed_route(
        public::my_payments::show,
        (tenancy::company().await?.slug, booking.id),
    )?))
}

/// The guest shows that they paid. The office checks it.
pub async fn send(booking_id: u64, new: NewPayment) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = lock(booking_id).await?;

        if !ways().await?.iter().any(|way| way.name == new.way) {
            invalid!(way => "This way to pay just changed. Reload the page and choose again.");
        }

        if booking
            .payments
            .iter()
            .filter(|payment| payment.status == PaymentStatus::Waiting)
            .count()
            >= MAX_WAITING
        {
            invalid!(status => "We are still checking what you sent. Contact us if you need to add more.");
        }

        if new.reference.is_none() && new.proof.is_none() {
            invalid!(proof => "Add a picture of your receipt, or type its number.");
        }

        refuse_other_days(new.paid_on, &booking)?;
        let payment = add(&booking, new, PaymentStatus::Waiting, None).await?;
        hold_longer(&departure, &booking).await?;
        audit::changed(None, AuditAction::PaymentSent, &booking, None, line(&payment)).await?;

        office_alerts::send(
            &booking,
            &departure,
            &format!("A payment to check for booking {}", booking.reference),
            &format!(
                "The guest says they paid {} by {}. Look for it in your account, then accept or refuse it.",
                pesos(payment.amount_centavos),
                payment.way
            ),
        )
        .await
    })
    .await
}

/// The office has the money. Answers whether there are seats for the guests, which can fail when a hold ran out.
pub async fn record(actor: &User, booking_id: u64, new: NewPayment) -> laravel::Result<bool> {
    atomically(async || {
        let (departure, booking) = lock(booking_id).await?;
        refuse_unknown_way(&new.way).await?;
        refuse_other_days(new.paid_on, &booking)?;
        refuse_again(&booking, &new, PaymentKind::Payment)?;
        let payment = add(&booking, new, PaymentStatus::Accepted, Some(actor)).await?;
        audit::changed(
            Some(actor),
            AuditAction::PaymentRecorded,
            &booking,
            None,
            line(&payment),
        )
        .await?;

        settle(Some(actor), &departure, booking.id, &payment).await
    })
    .await
}

/// Money that a guide got in the hand at the meeting point. The phone may send it later, and more than once.
pub async fn collect(
    actor: &User,
    booking_id: u64,
    key: &str,
    amount_centavos: i64,
    ago: SignedDuration,
) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = lock(booking_id).await?;

        if Payment::query().filter(Payment::phone_key.eq(key)).exists().await? {
            return Ok(());
        }

        if !departure.takes_check_ins()? {
            invalid!(amount_centavos => "Not saved. Money is taken here from the day of the trip until it is completed. Tell the office.");
        }

        let left = left_at_check_in(&booking)?;

        if left <= 0 {
            invalid!(amount_centavos => "Not saved. Everything is paid already, so give the money back.");
        }

        if amount_centavos > left {
            invalid!(amount_centavos => format!(
                "Not saved. Only {} is left to pay. Give back the rest and add it again.",
                pesos(left)
            ));
        }

        let payment = create!(Payment {
            booking_id: booking.id,
            kind: PaymentKind::Payment,
            status: PaymentStatus::Accepted,
            way: CASH,
            amount_centavos: amount_centavos,
            paid_on: philippine_time::day_of(laravel::now().timestamp() - ago)?,
            phone_key: key,
            added_by: actor.name.as_str(),
        })
        .await?;
        audit::changed(Some(actor), AuditAction::PaymentRecorded, &booking, None, line(&payment)).await?;

        // It never confirms a seat, because the boat may be full by now...
        let (_, booking) = lock(booking.id).await?;
        let mut paragraphs = vec![thanks(&payment)];
        let left = left_at_check_in(&booking)?;
        paragraphs.push(if left > 0 {
            format!("{} is left to pay before you join.", pesos(left))
        } else {
            "Everything is paid.".to_owned()
        });

        send_receipt(Some(actor), &booking, &payment, paragraphs).await
    })
    .await
}

/// What the guests with a seat still have to pay. A seat that nobody confirmed isn't theirs, so it keeps no one from
/// the trip. Needs the guests, the payments and the departure.
pub fn left_at_check_in(booking: &Booking) -> laravel::Result<i64> {
    let now = laravel::now().timestamp();
    let without_seat: i64 = booking
        .guests
        .iter()
        .filter(|guest| matches!(guest.state_at(now), SeatState::Held | SeatState::Expired))
        .map(|guest| booking.price_of(guest))
        .sum();

    Ok((Money::of(booking)?.left_centavos - without_seat).max(0))
}

/// Let the guests join although they owe money. The reason stays with the booking.
pub async fn except(actor: &User, booking_id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let (departure, mut booking) = lock(booking_id).await?;

        if departure.status.is_final() {
            invalid!(status => format!("This departure is {}, so nobody checks in any more.", departure.status.word()));
        }

        let left = left_at_check_in(&booking)?;

        if left <= 0 {
            invalid!(status => "Everything is paid, so these guests can join.");
        }

        let before = json!({ "reason": booking.balance_exception_reason });
        update!(booking {
            balance_exception_reason: reason
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::BalanceExcepted,
            &booking,
            Some(before),
            json!({ "reason": reason, "left_centavos": left }),
        )
        .await
    })
    .await
}

/// The company's provider has the money. Answers whether nothing is left to sort out: the guests have their seats, and
/// didn't pay more than they owe. Only `online_payments` calls this, after it asked the provider.
pub async fn receive(
    booking_id: u64,
    account: &PaymentAccount,
    number: &str,
    amount_centavos: i64,
) -> laravel::Result<bool> {
    let provider = account.provider;

    atomically(async || {
        let (departure, booking) = lock(booking_id).await?;
        let payment = create!(Payment {
            booking_id: booking.id,
            kind: PaymentKind::Payment,
            status: PaymentStatus::Accepted,
            payment_account_id: account.id,
            way: provider.way(),
            amount_centavos: amount_centavos,
            paid_on: philippine_time::today()?,
            reference: number,
            reference_key: online_key(provider, number),
            checked_by: provider.name(),
            checked_at: laravel::now(),
        })
        .await?;
        audit::changed(None, AuditAction::PaymentReceived, &booking, None, line(&payment)).await?;

        Ok(settle(None, &departure, booking.id, &payment).await?
            && Money::of(&lock(booking_id).await?.1)?.left_centavos >= 0)
    })
    .await
}

/// Pay what is left of a booking with a gift voucher, as far as it goes. Nobody as the actor means the guest. The
/// booking gets its seats, or nothing is taken from the voucher.
pub async fn use_voucher(actor: Option<&User>, booking_id: u64, code: &str) -> laravel::Result<Payment> {
    atomically(async || {
        let (departure, booking) = lock(booking_id).await?;

        if actor.is_none()
            && (departure.status.is_final() || matches!(booking.state(), SeatState::Cancelled | SeatState::Expired))
        {
            invalid!(code => "Your seats are no longer held, so we took nothing from the voucher. Contact us first.");
        }

        let money = Money::of(&booking)?;
        let left = money.left_centavos - money.waiting_centavos;

        if left <= 0 {
            invalid!(code => if money.waiting_centavos > 0 {
                "A payment that is still being checked covers everything. Nothing was taken from the voucher."
            } else {
                "Everything is paid already, so nothing was taken from the voucher."
            });
        }

        let (voucher, amount) = gift_vouchers::take(code, left).await?;
        let payment = create!(Payment {
            booking_id: booking.id,
            kind: PaymentKind::Payment,
            status: PaymentStatus::Accepted,
            way: gift_vouchers::WAY,
            amount_centavos: amount,
            paid_on: philippine_time::today()?,
            reference: voucher.reference.as_str(),
            gift_voucher_id: voucher.id,
            added_by: actor.map(|actor| actor.name.as_str()),
        })
        .await?;
        audit::changed(actor, AuditAction::PaymentRecorded, &booking, None, line(&payment)).await?;

        // This undoes everything above...
        if !settle(actor, &departure, booking.id, &payment).await? {
            invalid!(code => "Someone else has these seats now, so nothing was taken from the voucher. Choose another date first.");
        }

        Ok(payment)
    })
    .await
}

/// Give back what vouchers paid. It returns to the same vouchers, whose codes then work for it again.
pub async fn put_back_on_vouchers(actor: &User, booking_id: u64, amount_centavos: i64) -> laravel::Result<()> {
    atomically(async || {
        let (_, booking) = lock(booking_id).await?;
        let paid = paid_by_vouchers(&booking);
        let most: i64 = paid.values().sum();
        refuse_large(actor, &booking, amount_centavos).await?;
        refuse_again(
            &booking,
            &NewPayment {
                way: gift_vouchers::WAY.to_owned(),
                amount_centavos,
                paid_on: philippine_time::today()?,
                reference: None,
                proof: None,
            },
            PaymentKind::Refund,
        )?;

        if amount_centavos > most {
            invalid!(amount_centavos => format!("Gift vouchers paid {}, so you can't put back more.", pesos(most)));
        }

        let mut rest = amount_centavos;

        // Always in the same order, so two people who do this at once never wait for each other...
        for (id, paid) in paid {
            let amount = paid.min(rest);

            if amount == 0 {
                continue;
            }

            let voucher = gift_vouchers::put_back(id, amount).await?;
            let payment = create!(Payment {
                booking_id: booking.id,
                kind: PaymentKind::Refund,
                status: PaymentStatus::Accepted,
                way: gift_vouchers::WAY,
                amount_centavos: amount,
                paid_on: philippine_time::today()?,
                reference: voucher.reference.as_str(),
                gift_voucher_id: voucher.id,
                added_by: actor.name.as_str(),
            })
            .await?;
            audit::changed(Some(actor), AuditAction::RefundRecorded, &booking, None, line(&payment)).await?;
            rest -= amount;
        }

        let email = NewEmail {
            kind: GuestEmailKind::Refund,
            subject: format!("Your money back for {}", booking.reference),
            message: format!(
                "We put {} back on the gift voucher that paid for this booking. Use the same code for another trip. It \
                 never expires.",
                pesos(amount_centavos)
            ),
            once_key: None,
        };
        guest_emails::queue(Some(actor), &booking, email).await?;

        Ok(())
    })
    .await
}

/// What each gift voucher still pays of a booking, by its ID. Needs the payments.
pub fn paid_by_vouchers(booking: &Booking) -> BTreeMap<u64, i64> {
    let mut paid = BTreeMap::new();

    for payment in booking.payments.iter() {
        if let Some(id) = payment.gift_voucher_id {
            *paid.entry(id).or_default() += match payment.kind {
                PaymentKind::Payment => payment.amount_centavos,
                PaymentKind::Refund => -payment.amount_centavos,
            };
        }
    }

    paid
}

/// What can still go back to the guests as money. What a gift voucher paid goes back onto the voucher. Needs the guests,
/// the payments and the departure.
pub async fn refundable(booking: &Booking) -> laravel::Result<i64> {
    Ok(Money::of(booking)?.paid_centavos
        - paid_by_vouchers(booking).values().sum::<i64>()
        - online_refunds::leaving(booking.id).await?)
}

/// The money that the guest told us about is there. Answers the same as `record`.
pub async fn accept(actor: &User, id: u64) -> laravel::Result<bool> {
    atomically(async || {
        let (departure, booking, mut payment) = lock_waiting(id).await?;
        refuse_used(&payment.reference_key, None).await?;
        update!(payment {
            status: PaymentStatus::Accepted,
            checked_by: actor.name.as_str(),
            checked_at: laravel::now(),
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::PaymentAccepted,
            &booking,
            None,
            line(&payment),
        )
        .await?;

        settle(Some(actor), &departure, booking.id, &payment).await
    })
    .await
}

/// The money never came. The guest hears why and can send it again.
pub async fn refuse(actor: &User, id: u64, reason: &str) -> laravel::Result<()> {
    atomically(async || {
        let (_, booking, mut payment) = lock_waiting(id).await?;
        update!(payment {
            status: PaymentStatus::Refused,
            refusal_reason: reason,
            checked_by: actor.name.as_str(),
            checked_at: laravel::now(),
        })
        .await?;
        audit::changed(Some(actor), AuditAction::PaymentRefused, &booking, None, line(&payment)).await?;

        let email = NewEmail {
            kind: GuestEmailKind::PaymentRefused,
            subject: format!("We couldn't find your payment for {}", booking.reference),
            message: format!(
                "You told us about {} by {}, and we couldn't find it.\n\n{reason}",
                pesos(payment.amount_centavos),
                payment.way
            ),
            once_key: None,
        };
        guest_emails::queue(Some(actor), &booking, email).await?;

        Ok(())
    })
    .await
}

/// Write down money that went back to the guest. It can never be more than they paid.
pub async fn refund(actor: &User, booking_id: u64, new: NewPayment) -> laravel::Result<()> {
    write_refund(actor, booking_id, new, true).await
}

/// The same for money that the guest's bank took back. We sent nothing, so the guest hears nothing.
pub async fn write_down_loss(actor: &User, booking_id: u64, new: NewPayment) -> laravel::Result<()> {
    write_refund(actor, booking_id, new, false).await
}

async fn write_refund(actor: &User, booking_id: u64, new: NewPayment, tells_guest: bool) -> laravel::Result<()> {
    atomically(async || {
        let (_, booking) = lock(booking_id).await?;
        let paid = refundable(&booking).await?;
        refuse_unknown_way(&new.way).await?;
        refuse_large(actor, &booking, new.amount_centavos).await?;
        refuse_other_days(new.paid_on, &booking)?;
        refuse_again(&booking, &new, PaymentKind::Refund)?;

        if new.amount_centavos > paid {
            invalid!(amount_centavos => too_much(&booking, paid));
        }

        let payment = create!(Payment {
            booking_id: booking.id,
            kind: PaymentKind::Refund,
            status: PaymentStatus::Accepted,
            way: new.way,
            amount_centavos: new.amount_centavos,
            paid_on: new.paid_on,
            reference: new.reference,
            added_by: actor.name.as_str(),
        })
        .await?;
        audit::changed(Some(actor), AuditAction::RefundRecorded, &booking, None, line(&payment)).await?;

        if !tells_guest {
            return Ok(());
        }

        let email = NewEmail {
            kind: GuestEmailKind::Refund,
            subject: format!("Your money back for {}", booking.reference),
            message: format!(
                "We sent {} back to you by {}. Your bank can need a few days to show it.",
                pesos(payment.amount_centavos),
                payment.way
            ),
            once_key: None,
        };
        guest_emails::queue(Some(actor), &booking, email).await?;

        Ok(())
    })
    .await
}

/// Why no more than this goes back as money. Needs the payments.
pub fn too_much(booking: &Booking, most_centavos: i64) -> String {
    let most = pesos(most_centavos);

    if paid_by_vouchers(booking).values().any(|paid| *paid > 0) {
        format!("At most {most} can go back as money. What a gift voucher paid goes back onto the voucher.")
    } else {
        format!("The guests paid {most}, so you can't give back more.")
    }
}

/// Above the company's own limit, an Admin gives money back. It counts everything of the booking, so many small refunds
/// don't get around it. Needs the payments.
pub async fn refuse_large(actor: &User, booking: &Booking, amount_centavos: i64) -> laravel::Result<()> {
    let Some(limit) = tenancy::company().await?.refund_limit_centavos else {
        return Ok(());
    };

    if actor.is_admin() {
        return Ok(());
    }

    let before: i64 = booking
        .payments
        .iter()
        .filter(|payment| payment.kind == PaymentKind::Refund)
        .map(|payment| payment.amount_centavos)
        .sum();

    if before + online_refunds::leaving(booking.id).await? + amount_centavos > limit {
        invalid!(amount_centavos => format!("Only an Admin can give back more than {} for a booking.", pesos(limit)));
    }

    Ok(())
}

/// Payments that somebody has to check, the oldest first.
pub async fn waiting() -> laravel::Result<Vec<Payment>> {
    Payment::query()
        .with(Payment::booking.with((Booking::guests, Booking::departure.with(Departure::tour_package))))
        .filter(Payment::status.eq(PaymentStatus::Waiting))
        .order_by(Payment::id.asc())
        .get()
        .await
}

/// Tell guests when the day to pay everything is near. Those who pay at check-in read it in their trip reminder.
pub async fn remind(days: i64) -> laravel::Result<()> {
    if !takes().await? {
        return Ok(());
    }

    let today = philippine_time::today()?;
    let bookings = Booking::query()
        .with((
            Booking::guests,
            Booking::agent,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .filter(
            Booking::balance_due_days.gt(0)
                & Booking::departure.exists_where(Departure::departs_on.gt(today))
                & Booking::in_state(SeatState::Confirmed),
        )
        .order_by(Booking::id.asc())
        .get()
        .await?;

    for booking in &bookings {
        let money = Money::of(booking)?;

        if money.left_centavos <= 0 || money.due_on > today + days.days() || !booking.departure.takes_bookings()? {
            continue;
        }

        let once_key = format!("balance:{}:{}", booking.id, booking.departure.key_for_emails());

        if guest_emails::was_queued(&once_key).await? {
            continue;
        }

        let email = NewEmail {
            kind: GuestEmailKind::BalanceDue,
            subject: format!("What is left to pay for {}", booking.reference),
            message: money.rest(&booking.departure).unwrap_or_default(),
            once_key: Some(once_key),
        };
        guest_emails::queue(None, booking, email).await?;
    }

    Ok(())
}

/// Remove the receipts of a booking and what was written about them. The amounts and days stay.
pub async fn forget(booking_id: u64) -> laravel::Result<()> {
    for mut payment in Payment::query()
        .filter(Payment::booking_id.eq(booking_id))
        .get()
        .await?
    {
        let files = payment.proof.as_ref().map(|proof| proof.files()).unwrap_or_default();
        let reason = payment.refusal_reason.is_some().then_some(guest_details::DELETED);
        update!(payment {
            proof: None::<Json<ReportPhoto>>,
            reference: None::<String>,
            reference_key: None::<String>,
            refusal_reason: reason,
        })
        .await?;
        pictures::delete(files).await?;
    }

    Ok(())
}

/// After money came in: confirm the seats it pays for, and thank the guest.
async fn settle(
    actor: Option<&User>,
    departure: &Departure,
    booking_id: u64,
    payment: &Payment,
) -> laravel::Result<bool> {
    let (_, booking) = lock(booking_id).await?;
    let money = Money::of(&booking)?;
    let was_waiting = booking
        .guests
        .iter()
        .any(|guest| guest.cancelled_at.is_none() && guest.confirmed_at.is_none());
    let is_secured = money.paid_centavos >= booking.downpayment();
    let has_seats = !was_waiting || !is_secured || bookings::confirm_paid(actor, &booking, departure).await?;

    let mut paragraphs = vec![thanks(payment)];

    if !has_seats {
        paragraphs.push(
            "Your seats were free again before the payment arrived, and someone else has them now. We'll contact you \
             about another date or your money back."
                .to_owned(),
        );
    } else if was_waiting && is_secured {
        paragraphs.push("Your booking is confirmed.".to_owned());
    }

    if has_seats {
        paragraphs.push(match money.left_centavos {
            0.. => money
                .rest(departure)
                .unwrap_or_else(|| "Everything is paid.".to_owned()),
            left => format!(
                "That is {} more than this booking costs. We'll contact you about it.",
                pesos(-left)
            ),
        });
    }

    send_receipt(actor, &booking, payment, paragraphs).await?;

    Ok(has_seats)
}

fn thanks(payment: &Payment) -> String {
    format!(
        "We received {} by {}. Thank you!",
        pesos(payment.amount_centavos),
        payment.way
    )
}

async fn send_receipt(
    actor: Option<&User>,
    booking: &Booking,
    payment: &Payment,
    paragraphs: Vec<String>,
) -> laravel::Result<()> {
    let email = NewEmail {
        kind: GuestEmailKind::PaymentAccepted,
        subject: format!("We received your payment for {}", booking.reference),
        message: paragraphs.join("\n\n"),
        once_key: Some(format!("payment:{}", payment.id)),
    };
    guest_emails::queue(actor, booking, email).await?;

    Ok(())
}

async fn add(
    booking: &Booking,
    new: NewPayment,
    status: PaymentStatus,
    actor: Option<&User>,
) -> laravel::Result<Payment> {
    let reference_key = new.reference.as_deref().and_then(|text| key(&new.way, text));

    if booking.payments.iter().any(|payment| {
        payment.reference_key.is_some()
            && payment.reference_key == reference_key
            && payment.kind == PaymentKind::Payment
            && payment.status != PaymentStatus::Refused
    }) {
        invalid!(reference => "This payment is already on the booking.");
    }

    // A guest never learns that a number belongs to another booking, and the office does...
    if status == PaymentStatus::Accepted {
        refuse_used(&reference_key, Some("reference")).await?;
    }

    create!(Payment {
        booking_id: booking.id,
        kind: PaymentKind::Payment,
        status: status,
        way: new.way,
        amount_centavos: new.amount_centavos,
        paid_on: new.paid_on,
        reference: new.reference,
        reference_key: reference_key,
        proof: new.proof.map(Json),
        added_by: actor.map(|actor| actor.name.as_str()),
    })
    .await
}

/// One transfer pays for one booking or one gift voucher. The database refuses a second one too.
pub async fn refuse_used(reference_key: &Option<String>, field: Option<&str>) -> laravel::Result<()> {
    let Some(key) = reference_key else {
        return Ok(());
    };
    // The database looks at bookings and at vouchers, but not at both. So whoever comes second waits here...
    db::query!("SELECT pg_advisory_xact_lock(hashtextextended(current_company_id() || ':' || {key}, 0))")
        .statement()
        .await?;
    let used = Payment::query()
        .with(Payment::booking)
        .filter(
            Payment::reference_key.eq(key)
                & Payment::status.eq(PaymentStatus::Accepted)
                & Payment::kind.eq(PaymentKind::Payment),
        )
        .first()
        .await?;

    if let Some(used) = used {
        invalid!(field.unwrap_or("status") => format!(
            "This number already paid for booking {}. One transfer can't count twice.",
            used.booking.reference
        ));
    }

    let used = GiftVoucher::query()
        .filter(
            GiftVoucher::reference_key.eq(key)
                & GiftVoucher::status.is_in([GiftVoucherStatus::Active, GiftVoucherStatus::Returned]),
        )
        .first()
        .await?;

    if let Some(used) = used {
        invalid!(field.unwrap_or("status") => format!(
            "This number already paid for gift voucher {}. One transfer can't count twice.",
            used.reference
        ));
    }

    Ok(())
}

/// What a provider's own number is kept as. Nobody can type a number that looks like it.
pub fn online_key(provider: Provider, number: &str) -> String {
    format!("online/{}/{number}", provider.name())
}

/// The number of a receipt, however someone types it.
pub fn key(way: &str, reference: &str) -> Option<String> {
    let number: String = reference
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_uppercase();

    (!number.is_empty()).then(|| format!("{}:{number}", way.trim().to_lowercase()))
}

pub async fn refuse_unknown_way(way: &str) -> laravel::Result<()> {
    if way != CASH
        && !PaymentWay::query().filter(PaymentWay::name.eq(way)).exists().await?
        && !online_ways().await?.iter().any(|online| online == way)
    {
        invalid!(way => "Choose how it was paid.");
    }

    Ok(())
}

/// Someone who presses Save twice means one payment. Cash has no number that would tell.
fn refuse_again(booking: &Booking, new: &NewPayment, kind: PaymentKind) -> laravel::Result<()> {
    let just_now = laravel::now().timestamp() - 1.minute();

    if booking.payments.iter().any(|payment| {
        payment.kind == kind
            && payment.status == PaymentStatus::Accepted
            && payment.created_at > just_now
            && payment.way == new.way
            && payment.amount_centavos == new.amount_centavos
            && payment.paid_on == new.paid_on
            && (payment.reference == new.reference || payment.gift_voucher_id.is_some())
    }) {
        invalid!(status => "You just added this. If it was paid twice, add it again in a minute.");
    }

    Ok(())
}

fn refuse_other_days(day: Date, booking: &Booking) -> laravel::Result<()> {
    if day > philippine_time::today()? {
        invalid!(paid_on => "This day hasn't come yet.");
    }

    // A guest can pay before the office writes the booking down, but never years before...
    if day < philippine_time::day_of(booking.created_at)? - 1.year() {
        invalid!(paid_on => "This is long before the booking was made.");
    }

    Ok(())
}

/// Whoever showed that they paid keeps their seats while the office looks for the money.
async fn hold_longer(departure: &Departure, booking: &Booking) -> laravel::Result<()> {
    let until = laravel::now().timestamp() + CHECK_HOURS.hours();

    hold_until(departure, booking, until).await
}

/// Never past the moment that bookings close, and never shorter than it was. Needs the locks and the guests.
pub async fn hold_until(departure: &Departure, booking: &Booking, until: Timestamp) -> laravel::Result<()> {
    // Someone else may have the boat since this hold ran out...
    if !boats::is_still_theirs(departure).await? {
        return Ok(());
    }

    let now = laravel::now().timestamp();
    let until = until.min(departure.booking_cutoff()?);

    for guest in &*booking.guests {
        if guest.state_at(now) == SeatState::Held && guest.held_until.is_some_and(|held| held < until) {
            let mut guest = Guest::clone(guest);
            update!(guest { held_until: until }).await?;
        }
    }

    Ok(())
}

fn line(payment: &Payment) -> Value {
    json!({
        "way": payment.way,
        "amount_centavos": payment.amount_centavos,
        "paid_on": payment.paid_on,
        "reason": payment.refusal_reason,
    })
}

async fn lock(booking_id: u64) -> laravel::Result<(Departure, Booking)> {
    let (departure, mut booking) = bookings::lock(booking_id).await?;
    booking
        .load((Booking::payments, Booking::departure.with(Departure::tour_package)))
        .await?;

    Ok((departure, booking))
}

/// Lock the booking first, so whoever comes second sees that the payment was checked.
async fn lock_waiting(id: u64) -> laravel::Result<(Departure, Booking, Payment)> {
    let booking_id = Payment::find(id).await?.or_abort(404)?.booking_id;
    let (departure, booking) = lock(booking_id).await?;
    let payment = booking
        .payments
        .iter()
        .find(|payment| payment.id == id)
        .cloned()
        .or_abort(404)?;

    if payment.status != PaymentStatus::Waiting {
        invalid!(status => "Someone already checked this payment.");
    }

    Ok((departure, booking, payment))
}
