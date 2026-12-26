//! Paying online at the company's own provider. A guest's browser only says that they came back. Whether they paid is
//! always asked at the provider, and counted once, by `payments::receive`.

use laravel::context;
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::url;
use laravel::validation::invalid;

use crate::actions::payments::{self, Money};
use crate::actions::{atomically, audit, bookings, gift_vouchers, office_alerts};
use crate::gateways::{self, Answer, Keys, NewPage, Trouble};
use crate::http::handlers::public;
use crate::models::{
    AuditAction, Booking, Departure, DepartureStatus, GiftVoucher, GiftVoucherStatus, OnlinePayment,
    OnlinePaymentStatus, OnlineRefund, OnlineRefundStatus, Payment, PaymentAccount, PaymentKind, PaymentStatus,
    Provider, SeatState, User,
};
use crate::{readable_code, tenancy};

/// Providers refuse or lose money on less.
pub const LEAST_CENTAVOS: i64 = 10_000;

/// Someone who comes back within this time gets the same page again, so they never pay on two.
const SAME_PAGE_MINUTES: i64 = 30;

/// After this long without a clear answer, a person has to look.
const GIVE_UP_DAYS: i64 = 7;

/// Guests who pay keep their seats meanwhile, but not much longer than a booking from the site waits.
const LONGEST_HOLD_HOURS: i64 = 48;

const STOPPED: &str = "Guests can't pay online at the moment";

/// What a page is for.
#[derive(Clone, Copy)]
enum Purpose {
    Booking(u64),
    Voucher(u64),
    /// An Admin tries the provider.
    Try,
}

impl Purpose {
    fn booking_id(self) -> Option<u64> {
        match self {
            Self::Booking(id) => Some(id),
            _ => None,
        }
    }

    fn voucher_id(self) -> Option<u64> {
        match self {
            Self::Voucher(id) => Some(id),
            _ => None,
        }
    }
}

pub enum Started {
    /// Send the guest to this address.
    Page(String),
    /// They had paid already.
    Paid,
    /// The provider doesn't work at the moment.
    Failed,
}

/// The account in use, also one that only takes test money.
pub async fn account() -> laravel::Result<Option<PaymentAccount>> {
    PaymentAccount::query()
        .filter(PaymentAccount::retired_at.is_null())
        .first()
        .await
}

/// The account that guests can pay with.
pub async fn live() -> laravel::Result<Option<PaymentAccount>> {
    Ok(account()
        .await?
        .filter(|account| !account.is_test && (account.provider != Provider::Practice || gateways::has_practice())))
}

/// Use this account from now on. It has to open a page to pay on first, so nobody finds out from a guest that a key is
/// wrong.
pub async fn connect(actor: &User, new: Keys) -> laravel::Result<()> {
    if let Err(trouble) = prove(&new).await {
        invalid!(status => trouble.text(new.provider));
    }

    let key: Vec<char> = new.secret_key.chars().collect();
    let ending: String = key[key.len().saturating_sub(4)..].iter().collect();

    atomically(async || {
        retire().await?;
        let account = create!(PaymentAccount {
            provider: new.provider,
            is_test: new.is_test,
            secret_key: new.secret_key,
            public_key: new.public_key,
            key_ending: ending,
            methods: Json(new.methods),
        })
        .await?;

        audit::created(Some(actor), AuditAction::PaymentAccountConnected, &account).await
    })
    .await?;

    forget_keys().await
}

/// Guests can't pay online from now on. What they are paying at this moment still counts.
pub async fn disconnect(actor: &User) -> laravel::Result<()> {
    atomically(async || {
        if let Some(account) = retire().await? {
            audit::created(Some(actor), AuditAction::PaymentAccountRemoved, &account).await?;
        }

        Ok(())
    })
    .await?;

    forget_keys().await
}

/// A page to pay on with test money, for an Admin.
pub async fn try_out(account: PaymentAccount) -> laravel::Result<String> {
    if !account.is_test {
        invalid!(status => "Only test keys can be tried. These take real money.");
    }

    let reference = format!("TRY-{}", readable_code::generate(12));
    let company = tenancy::company().await?;
    let page = NewPage {
        title: format!("A test for {}", company.name),
        amount_centavos: LEAST_CENTAVOS,
        return_url: format!(
            "{}/settings/payments/online/tries/{reference}",
            tenancy::company_url(&company.slug)
        ),
        reference,
    };

    match open(&account, Purpose::Try, page).await? {
        Ok(url) => Ok(url),
        Err(trouble) => invalid!(status => trouble.text(account.provider)),
    }
}

/// The guest wants to pay what is due now, or everything.
pub async fn start(booking_id: u64, pays_all: bool) -> laravel::Result<Started> {
    let account = needed().await?;
    let purpose = Purpose::Booking(booking_id);

    if is_paid(purpose).await? {
        return Ok(Started::Paid);
    }

    let booking = Booking::query()
        .with((
            Booking::guests,
            Booking::payments,
            Booking::departure.with(Departure::tour_package),
        ))
        .find_or_fail(booking_id)
        .await?;
    let money = Money::of(&booking)?;
    let is_gone = booking.departure.status == DepartureStatus::Cancelled;

    if is_gone || matches!(booking.state(), SeatState::Cancelled | SeatState::Expired) {
        invalid!(status => "Your seats are no longer held. Contact us before you pay.");
    }

    // What the office is still checking isn't asked again, the same as on the page...
    let due = money.due_now_centavos - money.waiting_centavos;
    let amount = if pays_all || due <= 0 {
        money.left_centavos - money.waiting_centavos
    } else {
        due
    };

    if amount < LEAST_CENTAVOS {
        invalid!(status => "This is too little to pay online. Choose another way.");
    }

    let reference = format!("{}-{}", booking.reference, readable_code::generate(12));
    let slug = tenancy::company().await?.slug;
    let page = NewPage {
        title: format!(
            "{}, booking {}",
            booking.departure.tour_package.title, booking.reference
        ),
        amount_centavos: amount,
        return_url: url::signed_route(public::my_online_payments::show, (slug, booking.id, reference.as_str()))?,
        reference,
    };

    match page_for(account, purpose, page).await? {
        Ok(url) => {
            hold(booking_id).await?;

            Ok(Started::Page(url))
        }
        Err(news) => {
            if let Some(text) = news {
                office_alerts::send(&booking, &booking.departure, STOPPED, &text).await?;
            }

            Ok(Started::Failed)
        }
    }
}

/// Someone wants to pay for the gift voucher they ordered.
pub async fn start_for_voucher(voucher_id: u64) -> laravel::Result<Started> {
    let account = needed().await?;
    let purpose = Purpose::Voucher(voucher_id);

    if is_paid(purpose).await? {
        return Ok(Started::Paid);
    }

    let voucher = GiftVoucher::find_or_fail(voucher_id).await?;

    if voucher.status != GiftVoucherStatus::Unpaid {
        invalid!(status => "This voucher doesn't wait for a payment any more. Reload the page.");
    }

    let reference = format!("{}-{}", voucher.reference, readable_code::generate(12));
    let company = tenancy::company().await?;
    let page = NewPage {
        title: format!("Gift voucher {} of {}", voucher.reference, company.name),
        amount_centavos: voucher.amount_centavos,
        return_url: url::signed_route(
            public::my_gift_voucher_payments::show,
            (company.slug, voucher.id, reference.as_str()),
        )?,
        reference,
    };

    match page_for(account, purpose, page).await? {
        Ok(url) => Ok(Started::Page(url)),
        Err(news) => {
            if let Some(text) = news {
                gift_vouchers::alert(&voucher, STOPPED, &text).await?;
            }

            Ok(Started::Failed)
        }
    }
}

/// Ask the provider what happened on a page, and count the money when it is there. Safe to run any number of times, and
/// by several people at once.
pub async fn check(id: u64) -> laravel::Result<OnlinePaymentStatus> {
    let page = OnlinePayment::query()
        .with(OnlinePayment::payment_account)
        .find_or_fail(id)
        .await?;

    if page.status != OnlinePaymentStatus::Open {
        return Ok(page.status);
    }

    match gateways::ask(
        &Keys::from(&*page.payment_account),
        &page.reference,
        &page.provider_reference,
    )
    .await
    {
        Ok(Answer::Paid {
            id: number,
            amount_centavos,
        }) => {
            count(&page, &number, amount_centavos).await?;

            Ok(OnlinePaymentStatus::Paid)
        }
        Ok(Answer::Closed) => finish(page.id, OnlinePaymentStatus::Closed).await,
        Ok(Answer::Open) => Ok(OnlinePaymentStatus::Open),
        Err(trouble) => {
            report(&page, &trouble);

            Ok(OnlinePaymentStatus::Open)
        }
    }
}

/// Every page that still waits for an answer.
pub async fn waiting() -> laravel::Result<Vec<u64>> {
    Ok(OnlinePayment::query()
        .filter(OnlinePayment::status.eq(OnlinePaymentStatus::Open))
        .order_by(OnlinePayment::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|page| page.id)
        .collect())
}

/// Ask about one page that waits, and close it when its time is over.
pub async fn follow(id: u64) -> laravel::Result<()> {
    if check(id).await? != OnlinePaymentStatus::Open {
        return Ok(());
    }

    let page = OnlinePayment::query()
        .with(OnlinePayment::payment_account)
        .find_or_fail(id)
        .await?;
    let now = laravel::now().timestamp();

    if page.created_at + (GIVE_UP_DAYS * 24).hours() < now {
        finish(id, OnlinePaymentStatus::Closed).await?;

        return alert(
            &page,
            "Look for an online payment",
            "We couldn't find out whether a guest paid. Look for the number",
        )
        .await;
    }

    // Maya closes its pages itself after an hour. The others wait until someone closes them...
    let minutes = match page.payment_account.provider {
        Provider::Maya => gateways::OPEN_MINUTES * 2,
        _ => gateways::OPEN_MINUTES,
    };

    if page.created_at + minutes.minutes() < now {
        close(&page).await?;
    }

    Ok(())
}

/// Keys of accounts that nobody uses, once nothing waits for them any more.
pub async fn forget_keys() -> laravel::Result<()> {
    for mut account in PaymentAccount::query()
        .filter(PaymentAccount::retired_at.is_not_null() & PaymentAccount::secret_key.is_not_null())
        .get()
        .await?
    {
        let is_needed = OnlinePayment::query()
            .filter(
                OnlinePayment::payment_account_id.eq(account.id) & OnlinePayment::status.eq(OnlinePaymentStatus::Open),
            )
            .exists()
            .await?
            || OnlineRefund::query()
                .filter(
                    OnlineRefund::payment_account_id.eq(account.id)
                        & OnlineRefund::status.is_in([OnlineRefundStatus::Asked, OnlineRefundStatus::Sent]),
                )
                .exists()
                .await?;

        if !is_needed {
            update!(account {
                secret_key: None::<Encrypted<String>>,
                public_key: None::<Encrypted<String>>,
            })
            .await?;
        }
    }

    Ok(())
}

/// Open a page to pay on and close it again, and ask about it in between.
async fn prove(keys: &Keys) -> Result<(), Trouble> {
    let reference = format!("CHECK-{}", readable_code::generate(12));
    let page = gateways::open(
        keys,
        &NewPage {
            title: "Checking the keys. Nobody pays this.".to_owned(),
            amount_centavos: LEAST_CENTAVOS,
            return_url: laravel::config().app.url.clone(),
            reference: reference.clone(),
        },
    )
    .await?;
    gateways::ask(keys, &reference, &page.provider_reference).await?;
    gateways::close(keys, &page.provider_reference).await?;

    Ok(())
}

async fn open(account: &PaymentAccount, purpose: Purpose, page: NewPage) -> laravel::Result<Result<String, Trouble>> {
    let opened = match gateways::open(&account.into(), &page).await {
        Ok(opened) => opened,
        Err(trouble) => return Ok(Err(trouble)),
    };
    create!(OnlinePayment {
        payment_account_id: account.id,
        booking_id: purpose.booking_id(),
        gift_voucher_id: purpose.voucher_id(),
        reference: page.reference,
        provider_reference: opened.provider_reference,
        url: opened.url.as_str(),
        amount_centavos: page.amount_centavos,
        status: OnlinePaymentStatus::Open,
    })
    .await?;

    Ok(Ok(opened.url))
}

async fn open_pages(purpose: Purpose) -> laravel::Result<Vec<OnlinePayment>> {
    OnlinePayment::query()
        .with(OnlinePayment::payment_account)
        .filter(
            OnlinePayment::booking_id.eq(purpose.booking_id())
                & OnlinePayment::gift_voucher_id.eq(purpose.voucher_id())
                & OnlinePayment::status.eq(OnlinePaymentStatus::Open),
        )
        .order_by(OnlinePayment::id.asc())
        .get()
        .await
}

async fn needed() -> laravel::Result<PaymentAccount> {
    match live().await? {
        Some(account) => Ok(account),
        None => invalid!(status => "Paying online just stopped. Reload the page and choose another way."),
    }
}

/// Whether the money already came from a page that is still open.
async fn is_paid(purpose: Purpose) -> laravel::Result<bool> {
    for page in open_pages(purpose).await? {
        if check(page.id).await? == OnlinePaymentStatus::Paid {
            return Ok(true);
        }
    }

    Ok(false)
}

/// The address to pay at: the page they opened a moment ago, or a new one that takes the place of the others. When the
/// provider fails, it answers with what to tell the office, the first time only.
async fn page_for(
    mut account: PaymentAccount,
    purpose: Purpose,
    page: NewPage,
) -> laravel::Result<Result<String, Option<String>>> {
    let recently = laravel::now().timestamp() - SAME_PAGE_MINUTES.minutes();

    for before in open_pages(purpose).await? {
        if before.amount_centavos == page.amount_centavos
            && before.payment_account_id == account.id
            && before.created_at > recently
        {
            return Ok(Ok(before.url));
        }

        close(&before).await?;
    }

    match open(&account, purpose, page).await? {
        Ok(url) => {
            if account.problem.is_some() {
                update!(account {
                    problem: None::<String>
                })
                .await?;
            }

            Ok(Ok(url))
        }
        Err(trouble) => {
            let text = trouble.text(account.provider);
            let is_new = account.problem.is_none();
            update!(account { problem: text.as_str() }).await?;

            Ok(Err(is_new.then(|| {
                format!("A guest tried to pay, and it didn't work. {text} Look under How guests pay.")
            })))
        }
    }
}

/// The page keeps its place in the list while a payment can still come from it.
async fn close(page: &OnlinePayment) -> laravel::Result<()> {
    let is_over = page.payment_account.provider == Provider::Maya
        && page.created_at + (gateways::OPEN_MINUTES * 2).minutes() < laravel::now().timestamp();

    match gateways::close(&Keys::from(&*page.payment_account), &page.provider_reference).await {
        Ok(is_closed) if is_closed || is_over => {
            finish(page.id, OnlinePaymentStatus::Closed).await?;
        }
        Ok(_) => {}
        Err(trouble) => report(page, &trouble),
    }

    Ok(())
}

/// Count the money of a page, once.
async fn count(page: &OnlinePayment, number: &str, amount_centavos: i64) -> laravel::Result<()> {
    if let Some(voucher_id) = page.gift_voucher_id {
        return count_for_voucher(page, voucher_id, number, amount_centavos).await;
    }

    let Some(booking_id) = page.booking_id else {
        finish(page.id, OnlinePaymentStatus::Paid).await?;
        let mut account = PaymentAccount::clone(&page.payment_account);

        return update!(account {
            tried_at: laravel::now()
        })
        .await
        .map(drop);
    };

    context::add_hidden(audit::CUSTOMER, true);
    let is_fine = atomically(async || {
        // The booking comes first, so of several who come back at once, one counts it and the others see that...
        bookings::lock(booking_id).await?;

        if lock(page.id).await?.status == OnlinePaymentStatus::Paid {
            return Ok(true);
        }

        finish(page.id, OnlinePaymentStatus::Paid).await?;

        payments::receive(booking_id, &page.payment_account, number, amount_centavos).await
    })
    .await?;

    if is_fine {
        return Ok(());
    }

    alert(
        page,
        "A payment needs your attention",
        "A guest paid online, but their seats are gone or they paid too much. Offer another date, or give money back. The \
         number is",
    )
    .await
}

/// Count money that the provider has for a page we gave up on, unless the office found it before us and wrote it down.
pub async fn count_found(page: &OnlinePayment, number: &str, amount_centavos: i64) -> laravel::Result<()> {
    if let Some(booking_id) = page.booking_id {
        let is_written = atomically(async || {
            bookings::lock(booking_id).await?;
            let is_written = Payment::query()
                .filter(
                    Payment::booking_id.eq(booking_id)
                        & Payment::kind.eq(PaymentKind::Payment)
                        & Payment::status.eq(PaymentStatus::Accepted)
                        & Payment::payment_account_id.is_null()
                        & Payment::way.eq(page.payment_account.provider.way())
                        & Payment::amount_centavos.eq(amount_centavos)
                        & Payment::created_at.gt(page.created_at),
                )
                .exists()
                .await?;

            if is_written {
                finish(page.id, OnlinePaymentStatus::Paid).await?;
            }

            Ok(is_written)
        })
        .await?;

        if is_written {
            return Ok(());
        }
    }

    count(page, number, amount_centavos).await
}

async fn count_for_voucher(
    page: &OnlinePayment,
    voucher_id: u64,
    number: &str,
    amount_centavos: i64,
) -> laravel::Result<()> {
    context::add_hidden(audit::CUSTOMER, true);
    let is_fine = atomically(async || {
        // The same order as for a booking...
        gift_vouchers::lock(voucher_id).await?;

        if lock(page.id).await?.status == OnlinePaymentStatus::Paid {
            return Ok(true);
        }

        finish(page.id, OnlinePaymentStatus::Paid).await?;

        gift_vouchers::receive(voucher_id, &page.payment_account, number, amount_centavos).await
    })
    .await?;

    if is_fine {
        return Ok(());
    }

    alert(
        page,
        "A gift voucher may be paid twice",
        "Someone paid online for a gift voucher, and paid for it before or sent a receipt too. Look at both, and give \
         back what came twice. The number is",
    )
    .await
}

async fn finish(id: u64, status: OnlinePaymentStatus) -> laravel::Result<OnlinePaymentStatus> {
    atomically(async || {
        let mut page = lock(id).await?;

        // Money that was counted stays counted...
        if page.status != OnlinePaymentStatus::Paid {
            update!(page {
                status: status,
                url: ""
            })
            .await?;
        }

        Ok(page.status)
    })
    .await
}

pub async fn lock(id: u64) -> laravel::Result<OnlinePayment> {
    OnlinePayment::query()
        .filter(OnlinePayment::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}

async fn hold(booking_id: u64) -> laravel::Result<()> {
    atomically(async || {
        let (departure, booking) = bookings::lock(booking_id).await?;
        let until = (laravel::now().timestamp() + gateways::OPEN_MINUTES.minutes())
            .min(booking.created_at + LONGEST_HOLD_HOURS.hours());

        payments::hold_until(&departure, &booking, until).await
    })
    .await
}

/// Two Admins who connect at once wait for each other here.
async fn retire() -> laravel::Result<Option<PaymentAccount>> {
    crate::actions::companies::lock(tenancy::company().await?.id).await?;
    let Some(mut account) = account().await? else {
        return Ok(None);
    };
    update!(account {
        retired_at: laravel::now()
    })
    .await?;

    Ok(Some(account))
}

async fn alert(page: &OnlinePayment, subject: &str, text: &str) -> laravel::Result<()> {
    let name = page.payment_account.provider.name();
    let text = format!("{text} {} at {name}.", page.reference);

    if let Some(voucher_id) = page.gift_voucher_id {
        let voucher = GiftVoucher::find_or_fail(voucher_id).await?;

        return gift_vouchers::alert(&voucher, subject, &text).await;
    }

    let Some(booking_id) = page.booking_id else {
        return Ok(());
    };
    let booking = Booking::query()
        .with((Booking::guests, Booking::departure.with(Departure::tour_package)))
        .find_or_fail(booking_id)
        .await?;

    office_alerts::send(&booking, &booking.departure, subject, &text).await
}

/// For whoever looks after the server. It has no key and nothing about the guest.
fn report(page: &OnlinePayment, trouble: &Trouble) {
    laravel::report(laravel::Error::msg(format!(
        "online payment {}: {trouble:?}",
        page.reference
    )));
}
