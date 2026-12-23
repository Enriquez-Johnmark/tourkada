//! W11.9: a company's own email service. A small mail server on this computer plays the service.

use std::sync::{Arc, Mutex};

use app::actions::email_accounts::{self, CompanyTransport};
use app::jobs::SendGuestEmail;
use app::mail::StaffAlert;
use app::models::{AuditAction, AuditLog, Booking, Company, EmailAccount, Guest, GuestEmail, GuestEmailStatus, User};
use app::tenancy::{self, Tenant};
use app::testing::red_carabao;
use laravel::mail::{self, Mailable, Transport};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

const PAGE: &str = "/settings/email";
const PASSWORD: &str = "correct horse";

/// What the server does with the next emails.
#[derive(Clone, Copy, Default)]
enum Mood {
    #[default]
    Accepts,
    KnowsNobody,
    IsFull,
}

#[derive(Default)]
struct Inbox {
    mood: Mood,
    /// Each email with everything that was said before it.
    emails: Vec<String>,
}

struct Service {
    port: u16,
    inbox: Arc<Mutex<Inbox>>,
}

impl Service {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let service = Self {
            port: listener.local_addr().unwrap().port(),
            inbox: Arc::default(),
        };
        let inbox = service.inbox.clone();
        tokio::spawn(async move {
            while let Ok((visitor, _)) = listener.accept().await {
                tokio::spawn(talk(visitor, inbox.clone()));
            }
        });

        service
    }

    fn becomes(&self, mood: Mood) {
        self.inbox.lock().unwrap().mood = mood;
    }

    fn emails(&self) -> Vec<String> {
        self.inbox.lock().unwrap().emails.clone()
    }
}

async fn talk(visitor: TcpStream, inbox: Arc<Mutex<Inbox>>) -> std::io::Result<()> {
    let (reader, mut writer) = visitor.into_split();
    let mut lines = BufReader::new(reader).lines();
    let mut said = String::new();
    writer.write_all(b"220 hello\r\n").await?;

    while let Some(line) = lines.next_line().await? {
        let mood = inbox.lock().unwrap().mood;
        let answer = match line.split(' ').next().unwrap_or_default() {
            "EHLO" => "250-hello\r\n250 AUTH PLAIN",
            // "trips@example.com" with the right password...
            "AUTH" if line == "AUTH PLAIN AHRyaXBzQGV4YW1wbGUuY29tAGNvcnJlY3QgaG9yc2U=" => "235 welcome",
            "AUTH" => "535 5.7.8 no",
            "RCPT" if matches!(mood, Mood::KnowsNobody) => "550 5.1.1 no such person",
            "RCPT" if matches!(mood, Mood::IsFull) => "550 5.4.5 too many today",
            "DATA" => {
                writer.write_all(b"354 go on\r\n").await?;

                while let Some(line) = lines.next_line().await?.filter(|line| line != ".") {
                    said += &format!("{line}\n");
                }

                inbox.lock().unwrap().emails.push(std::mem::take(&mut said));
                "250 thanks"
            }
            _ => "250 fine",
        };
        said += &format!("{line}\n");
        writer.write_all(format!("{answer}\r\n").as_bytes()).await?;
    }

    Ok(())
}

struct Office {
    company: Company,
    admin: User,
    service: Service,
}

async fn office() -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@example.com"
    })
    .await?;

    Ok(Office {
        company,
        admin: create!(User::factory().admin() { email: "ana@example.com" }).await?,
        service: Service::start().await,
    })
}

impl Office {
    async fn save(&self, app: &Application, password: &str) -> TestResponse {
        app.post(PAGE)
            .acting_as(&self.admin)
            .json(json!({
                "address": "trips@example.com",
                "server": "localhost",
                "port": self.service.port,
                "username": null,
                "password": password,
            }))
            .await
    }

    async fn in_use(&self) -> laravel::Result<EmailAccount> {
        create!(EmailAccount::factory() { server: "localhost", port: i32::from(self.service.port) }).await
    }

    /// Send a reminder to Maya, as the queue does.
    async fn email_maya(&self, app: &Application) -> laravel::Result<GuestEmailStatus> {
        let booking = Booking::factory().create().await?;
        create!(Guest::factory().lead() { booking: &booking, email: "maya@example.com" }).await?;
        let email = create!(GuestEmail::factory() {
            booking: &booking,
            recipient: "maya@example.com",
            status: GuestEmailStatus::Queued,
        })
        .await?;
        app.job(SendGuestEmail {
            company_id: self.company.id,
            guest_email_id: email.id,
        })
        .await
        .assert_succeeded();

        Ok(GuestEmail::find_or_fail(email.id).await?.status)
    }
}

#[laravel::test]
async fn an_admin_sees_a_test_email_before_guests_depend_on_it(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    app.get(PAGE)
        .acting_as(&office.admin)
        .await
        .assert_inertia()
        .component("settings/Email");

    office.save(&app, PASSWORD).await.assert_redirect();
    let emails = office.service.emails();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].contains("RCPT TO:<ana@example.com>"));
    assert!(emails[0].contains("Your email service works"));

    // Guests' emails wait until somebody saw it...
    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    assert_eq!(office.service.emails().len(), 1);

    app.post("/settings/email/tests")
        .acting_as(&office.admin)
        .await
        .assert_redirect();
    assert_eq!(office.service.emails().len(), 2);
    app.put(PAGE).acting_as(&office.admin).await.assert_redirect();
    // Pressing twice changes nothing...
    app.put(PAGE).acting_as(&office.admin).await.assert_redirect();

    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    let emails = office.service.emails();
    assert_eq!(emails.len(), 3);
    assert!(emails[2].contains("MAIL FROM:<trips@example.com>"));
    assert!(emails[2].contains("RCPT TO:<maya@example.com>"));
    assert!(
        emails[2].contains("From: \"Red Carabao\" <trips@example.com>"),
        "{}",
        emails[2]
    );
    assert!(emails[2].contains("Reply-To: <office@example.com>"), "{}", emails[2]);

    app.delete(PAGE).acting_as(&office.admin).await.assert_redirect();
    app.delete(PAGE).acting_as(&office.admin).await.assert_redirect();
    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    assert_eq!(office.service.emails().len(), 3);

    let actions: Vec<AuditAction> = AuditLog::query()
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        [
            AuditAction::EmailAccountSaved,
            AuditAction::EmailAccountConfirmed,
            AuditAction::EmailAccountRemoved
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_never_saved_and_a_right_one_never_shown(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    office.save(&app, "wrong").await.assert_invalid(&["password"]);
    assert!(EmailAccount::query().first().await?.is_none());

    office.save(&app, PASSWORD).await.assert_redirect();
    office.save(&app, "wrong").await.assert_invalid(&["password"]);
    assert_eq!(
        EmailAccount::query().first_or_fail().await?.password.as_str(),
        PASSWORD,
        "the details that work stay"
    );

    let page = app.get(PAGE).acting_as(&office.admin).await;
    assert!(page.text().contains("trips@example.com"));
    assert!(!page.text().contains(PASSWORD));
    let entries = AuditLog::query().get().await?;
    assert!(!serde_json::to_string(&entries)?.contains(PASSWORD));

    office.service.becomes(Mood::IsFull);
    office.save(&app, PASSWORD).await.assert_invalid(&["address"]);
    app.post("/settings/email/tests")
        .acting_as(&office.admin)
        .json(json!({}))
        .await
        .assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn only_a_real_email_server_can_be_asked(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let ask = async |server: &str, port: u16| {
        app.post(PAGE)
            .acting_as(&office.admin)
            .json(json!({ "address": "trips@example.com", "server": server, "port": port, "password": "x" }))
            .await
    };

    for server in ["https://smtp.example.com", "smtp.example.com/x", "intranet", "a b.c"] {
        ask(server, 465).await.assert_invalid(&["server"]);
    }

    // Our own network, by its number...
    for server in ["127.0.0.1", "169.254.169.254", "10.0.0.1"] {
        ask(server, 465).await.assert_invalid(&["server"]);
    }

    ask("smtp.example.com", 5432).await.assert_invalid(&["port"]);
    assert!(EmailAccount::query().first().await?.is_none());

    // And not again and again...
    for _ in 0..10 {
        ask("127.0.0.1", 465).await;
    }

    ask("127.0.0.1", 465).await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_service_that_stops_never_costs_a_guest_their_email(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    office.in_use().await?;
    office.service.becomes(Mood::IsFull);

    // Tourkada's own service sent it...
    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    assert!(office.service.emails().is_empty());
    let account = EmailAccount::query().first_or_fail().await?;
    assert!(account.problem.is_some());

    // The next ones don't wait for it...
    office.service.becomes(Mood::Accepts);
    office.email_maya(&app).await?;
    assert!(office.service.emails().is_empty());

    app.travel(16.minutes());
    office.email_maya(&app).await?;
    assert_eq!(office.service.emails().len(), 1);
    assert!(EmailAccount::query().first_or_fail().await?.problem.is_none());

    // A guest's wrong address is no problem of the service...
    office.service.becomes(Mood::KnowsNobody);
    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    assert!(EmailAccount::query().first_or_fail().await?.problem.is_none());

    Ok(())
}

#[laravel::test]
async fn the_office_hears_once_that_its_service_stopped(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    office.in_use().await?;
    office.service.becomes(Mood::IsFull);
    let mail = mail::fake();
    let email = async || {
        let alert = tenancy::within(Tenant::Company(office.company.id), async || {
            StaffAlert::about("Hello", "Hello", &[]).await
        })
        .await?;

        CompanyTransport
            .send(&mail::render(alert.build()?.to("maya@example.com"))?)
            .await
    };

    for _ in 0..2 {
        assert!(email().await.is_err());
        app.travel(16.minutes());
    }

    mail.assert_queued_times::<StaffAlert>(1);
    mail.assert_queued_to::<StaffAlert>("office@example.com");

    // Trying it again on the page is enough, once it works...
    office.service.becomes(Mood::Accepts);
    app.post("/settings/email/tests")
        .acting_as(&office.admin)
        .await
        .assert_redirect();
    let account = tenancy::within(Tenant::Company(office.company.id), email_accounts::account).await?;
    assert!(account.unwrap().problem.is_none());

    Ok(())
}

#[laravel::test]
async fn an_email_never_goes_through_another_companys_service(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let other = Company::factory().create().await?;
    tenancy::within(Tenant::Company(other.id), async || office.in_use().await.map(drop)).await?;

    assert_eq!(office.email_maya(&app).await?, GuestEmailStatus::Sent);
    assert!(office.service.emails().is_empty());

    Ok(())
}
