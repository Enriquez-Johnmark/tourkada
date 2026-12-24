//! W8.6: giving money back through the provider that took it. A provider hears about a refund once.

use app::jobs::{FollowOnlinePayments, SendOnlineRefund};
use app::mail::StaffAlert;
use app::models::{
    AuditAction, AuditLog, Booking, Company, Departure, DepartureStatus, Guest, GuestEmail, OnlineRefund,
    OnlineRefundStatus, Payment, PaymentAccount, PaymentKind, PaymentStatus, Provider, User,
};
use app::testing::red_carabao;
use laravel::http::client;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;

/// Ana paid ₱2,500 online with PayMongo and cancelled, so all of it goes back.
struct Trip {
    company: Company,
    booking: Booking,
    payment: Payment,
    account: PaymentAccount,
    manager: User,
}

async fn trip() -> laravel::Result<Trip> {
    trip_with(Provider::Paymongo).await
}

async fn trip_with(provider: Provider) -> laravel::Result<Trip> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@example.com"
    })
    .await?;
    let departure = Departure::factory().status(DepartureStatus::Scheduled).create().await?;
    let booking = create!(Booking::factory() { departure: &departure }).await?;
    create!(Guest::factory().lead().confirmed().cancelled() { booking: &booking, email: "ana@example.com" }).await?;
    let account = create!(PaymentAccount::factory() { provider: provider }).await?;
    let payment = create!(Payment::factory().accepted() {
        booking: &booking,
        way: provider.way(),
        amount_centavos: 250_000,
        reference: "pay_1",
        payment_account_id: account.id,
    })
    .await?;

    Ok(Trip {
        company,
        booking,
        payment,
        account,
        manager: User::factory().create().await?,
    })
}

impl Trip {
    async fn give_back(&self, app: &Application, user: &User, amount_centavos: i64) -> TestResponse {
        app.post(format!("/bookings/{}/online-refunds", self.booking.id))
            .json(json!({ "amount_centavos": amount_centavos }))
            .acting_as(user)
            .await
    }

    async fn write_down(&self, app: &Application, user: &User, amount_centavos: i64) -> TestResponse {
        app.post(format!("/bookings/{}/refunds", self.booking.id))
            .json(json!({ "way": "Cash", "amount_centavos": amount_centavos, "paid_on": self.payment.paid_on }))
            .acting_as(user)
            .await
    }
}

fn paymongo(status: &str) -> Value {
    json!({ "data": of_paymongo(status, "") })
}

fn of_paymongo(status: &str, notes: &str) -> Value {
    json!({ "id": "ref_1", "type": "refund", "attributes": { "status": status, "notes": notes } })
}

async fn last() -> laravel::Result<OnlineRefund> {
    OnlineRefund::query()
        .order_by(OnlineRefund::id.desc())
        .first_or_fail()
        .await
}

async fn refunds() -> laravel::Result<Vec<Payment>> {
    Payment::query()
        .filter(Payment::kind.eq(PaymentKind::Refund))
        .get()
        .await
}

#[laravel::test]
async fn money_goes_back_the_way_it_came(app: Application) -> laravel::Result<()> {
    let trip = trip().await?;
    let http = client::fake().with("api.paymongo.com/*", paymongo("succeeded"));

    app.get(format!("/bookings/{}", trip.booking.id))
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("payments.online_refund.most_centavos", 250_000)
        .equals("payments.online_refund.provider", "PayMongo");
    trip.give_back(&app, &trip.manager, 200_000).await.assert_redirect();

    let asked = last().await?;
    http.assert_sent(|request| {
        let body = request.data();
        let sent = &body["data"]["attributes"];

        request.url() == "https://api.paymongo.com/v1/refunds"
            && sent["payment_id"] == "pay_1"
            && sent["amount"] == 200_000
            && sent["notes"] == asked.reference.as_str()
    });
    assert_eq!(asked.status, OnlineRefundStatus::Done);
    let written = refunds().await?;
    assert_eq!(written.len(), 1);
    assert_eq!(
        (written[0].amount_centavos, written[0].status, written[0].way.as_str()),
        (200_000, PaymentStatus::Accepted, "PayMongo (online)")
    );
    assert_eq!(written[0].added_by.as_deref(), Some(trip.manager.name.as_str()));
    let email = GuestEmail::query().sole().await?;
    assert_eq!(email.subject, format!("Your money back for {}", trip.booking.reference));
    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert!(actions.contains(&AuditAction::RefundAsked) && actions.contains(&AuditAction::RefundRecorded));

    // Never more than what is left of it...
    trip.give_back(&app, &trip.manager, 50_001)
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.give_back(&app, &trip.manager, 50_000).await.assert_redirect();
    assert_eq!(refunds().await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_provider_hears_about_a_refund_once(app: Application) -> laravel::Result<()> {
    let trip = trip().await?;

    {
        // The money may have left, and only the answer is lost...
        let http = client::fake().with("api.paymongo.com/*", client::failed_connection());
        trip.give_back(&app, &trip.manager, 100_000).await.assert_redirect();
        app.job(SendOnlineRefund {
            company_id: trip.company.id,
            online_refund_id: last().await?.id,
        })
        .await
        .assert_succeeded();
        http.assert_sent_count(1);
    }

    assert_eq!(last().await?.status, OnlineRefundStatus::Sent);

    // Nobody can send it again or write it down twice meanwhile...
    trip.give_back(&app, &trip.manager, 100_000)
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.write_down(&app, &trip.manager, 150_001)
        .await
        .assert_invalid(&["amount_centavos"]);

    // It did leave, says the provider, and it takes some days...
    let reference = last().await?.reference;
    for (answer, status) in [
        (
            json!({ "data": [of_paymongo("succeeded", "another one")] }),
            OnlineRefundStatus::Sent,
        ),
        (
            json!({ "data": [of_paymongo("pending", &reference)] }),
            OnlineRefundStatus::Sent,
        ),
        (paymongo("processing"), OnlineRefundStatus::Sent),
        (paymongo("succeeded"), OnlineRefundStatus::Done),
        (paymongo("succeeded"), OnlineRefundStatus::Done),
    ] {
        let http = client::fake().with("api.paymongo.com/*", answer);
        app.job(FollowOnlinePayments).await.assert_succeeded();
        http.assert_not_sent(|request| request.method() == "POST");
        assert_eq!(last().await?.status, status);
    }

    assert_eq!(refunds().await?.len(), 1);
    assert_eq!(GuestEmail::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_refund_that_fails_reaches_the_office(app: Application) -> laravel::Result<()> {
    let trip = trip().await?;
    let mail = mail::fake();

    {
        let refusal = json!({ "errors": [{ "code": "x", "detail": "You have insufficient balance." }] });
        let _http = client::fake().with("api.paymongo.com/*", client::response().status(400).json(refusal));
        trip.give_back(&app, &trip.manager, 100_000).await.assert_redirect();
    }

    let refused = last().await?;
    assert_eq!(refused.status, OnlineRefundStatus::Failed);
    assert_eq!(
        refused.problem.as_deref(),
        Some("PayMongo says: You have insufficient balance.")
    );
    assert_eq!(mail.queued::<StaffAlert>().len(), 1);

    {
        let _http = client::fake().with("api.paymongo.com/*", paymongo("failed"));
        trip.give_back(&app, &trip.manager, 100_000).await.assert_redirect();
    }

    assert_eq!(last().await?.status, OnlineRefundStatus::Failed);

    // Nobody knows what became of this one, so a person looks before it is sent again...
    let _http = client::fake().with("api.paymongo.com/*", client::failed_connection());
    trip.give_back(&app, &trip.manager, 100_000).await.assert_redirect();
    app.travel(50.minutes());
    app.job(FollowOnlinePayments).await.assert_succeeded();
    assert_eq!(last().await?.status, OnlineRefundStatus::Sent);
    app.travel(20.minutes());
    app.job(FollowOnlinePayments).await.assert_succeeded();
    let lost = last().await?;
    assert_eq!(lost.status, OnlineRefundStatus::Failed);
    assert!(lost.problem.unwrap().contains(&lost.reference));
    assert_eq!(mail.queued::<StaffAlert>().len(), 3);
    assert!(refunds().await?.is_empty());

    app.get(format!("/bookings/{}", trip.booking.id))
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .has_count("payments.leaving", 1)
        .equals("payments.online_refund.most_centavos", 250_000);

    // Sent another way, so there is nothing left to do...
    app.travel(1.minute());
    trip.write_down(&app, &trip.manager, 100_000).await.assert_redirect();
    app.get(format!("/bookings/{}", trip.booking.id))
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .has_count("payments.leaving", 0);

    Ok(())
}

#[laravel::test]
async fn xendit_gives_back_the_way_it_wants(app: Application) -> laravel::Result<()> {
    let trip = trip_with(Provider::Xendit).await?;
    let refund =
        |status: &str, reference: &str| json!({ "refund_id": "rfd-1", "status": status, "reference_id": reference });

    {
        let http = client::fake().with("api.xendit.co/*", refund("PENDING", ""));
        trip.give_back(&app, &trip.manager, 100_050).await.assert_redirect();
        let reference = last().await?.reference;
        http.assert_sent(|request| {
            let body = request.data();

            request.url() == "https://api.xendit.co/v3/refunds"
                && request.has_header("api-version", "2024-11-11")
                && body["reference_id"] == reference.as_str()
                && body["payment_id"] == "pay_1"
                && body["amount"] == 1000.5
        });
        assert_eq!(last().await?.provider_reference.as_deref(), Some("rfd-1"));
    }

    {
        let http = client::fake().with("api.xendit.co/*", refund("SUCCEEDED", ""));
        app.job(FollowOnlinePayments).await.assert_succeeded();
        http.assert_sent(|request| request.url() == "https://api.xendit.co/v3/refunds/rfd-1");
    }

    assert_eq!(last().await?.status, OnlineRefundStatus::Done);

    // The answer was lost, and the provider's list has it...
    {
        let _http = client::fake().with("api.xendit.co/*", client::failed_connection());
        trip.give_back(&app, &trip.manager, 100_000).await.assert_redirect();
    }

    let reference = last().await?.reference;
    let http = client::fake().with(
        "api.xendit.co/*",
        json!([refund("FAILED", "x"), refund("SUCCEEDED", &reference)]),
    );
    app.job(FollowOnlinePayments).await.assert_succeeded();
    http.assert_sent(|request| request.url() == "https://api.xendit.co/v3/refunds?payment_id=pay_1");
    assert_eq!(last().await?.status, OnlineRefundStatus::Done);
    assert_eq!(refunds().await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn some_payments_cant_go_back_online(app: Application) -> laravel::Result<()> {
    let mut trip = trip().await?;
    let page = format!("/bookings/{}", trip.booking.id);

    // Maya has to be asked there, and an old account without its keys can't be asked at all...
    update!(trip.account {
        provider: Provider::Maya
    })
    .await?;
    trip.give_back(&app, &trip.manager, 100_000)
        .await
        .assert_invalid(&["amount_centavos"]);
    update!(trip.account {
        provider: Provider::Paymongo,
        secret_key: None::<laravel::crypt::Encrypted<String>>,
    })
    .await?;
    trip.give_back(&app, &trip.manager, 100_000)
        .await
        .assert_invalid(&["amount_centavos"]);
    app.get(page)
        .acting_as(&trip.manager)
        .await
        .assert_inertia()
        .equals("payments.online_refund", Value::Null);
    assert_eq!(OnlineRefund::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn above_the_limit_only_an_admin_gives_money_back(app: Application) -> laravel::Result<()> {
    let trip = trip().await?;
    let admin = User::factory().admin().create().await?;
    let _http = client::fake().with("api.paymongo.com/*", paymongo("pending"));
    let path = "/settings/payments/refund-limit";

    app.put(path)
        .json(json!({ "refund_limit_centavos": 100_000 }))
        .acting_as(&trip.manager)
        .await
        .assert_forbidden();
    app.put(path)
        .json(json!({ "refund_limit_centavos": 100_000 }))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/payments");

    trip.give_back(&app, &trip.manager, 100_001)
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.give_back(&app, &trip.manager, 60_000).await.assert_redirect();
    // Two small ones are as much as a large one...
    trip.write_down(&app, &trip.manager, 40_001)
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.write_down(&app, &trip.manager, 40_000).await.assert_redirect();
    trip.write_down(&app, &trip.manager, 1)
        .await
        .assert_invalid(&["amount_centavos"]);
    trip.write_down(&app, &admin, 50_000).await.assert_redirect();

    app.put(path)
        .json(json!({ "refund_limit_centavos": null }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    trip.write_down(&app, &trip.manager, 50_001).await.assert_redirect();

    Ok(())
}
