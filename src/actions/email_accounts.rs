//! The company's own email service. It sends what guests get, once an Admin saw that it works. When it fails, Tourkada's
//! own service sends the email, so no guest ever waits for one. Emails to staff never depend on it.

use laravel::mail::{self, Email, Mailable, Recipients, SentMessage, Transport, TransportOption};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::actions::{atomically, audit, companies};
use crate::config::mail::COMPANY_FIRST;
use crate::mail::{EmailTest, StaffAlert};
use crate::models::{AuditAction, EmailAccount, User};
use crate::smtp::{self, Service, Trouble};
use crate::tenancy::{self, Tenant};

/// After it failed, emails don't wait for it again until this has passed.
const REST_MINUTES: i64 = 15;

/// Whose email it is, for the moment when it is sent.
#[derive(Serialize, Deserialize)]
pub struct SentFor(pub u64);

impl TransportOption for SentFor {
    const NAME: &'static str = "tourkada.company";
}

pub async fn account() -> laravel::Result<Option<EmailAccount>> {
    EmailAccount::query().first().await
}

/// Queue an email to a guest, inside the company.
pub async fn queue<M: Mailable>(recipient: impl Recipients, email: M) -> laravel::Result<()> {
    mail::mailer(mailer().await?).to(recipient).queue(email).await
}

/// Send an email to a guest from a job. It runs outside the transaction, so a slow email service doesn't keep the
/// database waiting.
pub async fn send<M: Mailable>(company_id: u64, recipient: impl Recipients, email: M) -> laravel::Result<()> {
    let mailer = tenancy::within(Tenant::Company(company_id), mailer).await?;

    mail::mailer(mailer).to(recipient).send(email).await.map(drop)
}

async fn mailer() -> laravel::Result<String> {
    Ok(match usable().await? {
        Some(_) => COMPANY_FIRST.to_owned(),
        None => laravel::config().mail.default.clone(),
    })
}

async fn usable() -> laravel::Result<Option<EmailAccount>> {
    let rested = laravel::now().timestamp() - REST_MINUTES.minutes();

    Ok(account()
        .await?
        .filter(|account| account.confirmed_at.is_some() && account.problem_at.is_none_or(|failed| failed < rested)))
}

/// Keep these details once the service accepted a test email. Guests' emails wait until an Admin says that it arrived.
pub async fn save(actor: &User, new: Service) -> laravel::Result<()> {
    // Before anything is locked, because a server can take its time to answer...
    if let Err(trouble) = try_out(actor, &new).await? {
        match trouble {
            Trouble::SignIn => invalid!(password => trouble.text()),
            Trouble::Refused | Trouble::ThisEmail => invalid!(address => trouble.text()),
            _ => invalid!(server => trouble.text()),
        }
    }

    atomically(async || {
        lock().await?;

        if let Some(old) = account().await? {
            old.delete().await?;
        }

        let account = create!(EmailAccount {
            address: new.address,
            server: new.server,
            port: i32::from(new.port),
            username: new.username,
            password: new.password,
        })
        .await?;

        audit::created(Some(actor), AuditAction::EmailAccountSaved, &account).await
    })
    .await
}

/// Send the test email once more.
pub async fn try_again(actor: &User) -> laravel::Result<()> {
    let account = account().await?.or_abort(404)?;

    if let Err(trouble) = try_out(actor, &(&account).into()).await? {
        invalid!(status => trouble.text());
    }

    if account.problem.is_some() {
        works_again(account).await?;
    }

    Ok(())
}

async fn try_out(actor: &User, service: &Service) -> laravel::Result<Result<(), Trouble>> {
    if rate_limit::attempt(
        &format!("email-tests:{}", tenancy::company().await?.id),
        Limit::per(10, 10.minutes()),
    )
    .await?
    .is_err()
    {
        invalid!(status => "You tried this many times. Wait ten minutes, then try again.");
    }

    let email = mail::render(EmailTest::to(actor, &service.address).await?)?;

    Ok(smtp::send(service, &email).await)
}

/// An Admin has the test email, so guests' emails go through it from now on.
pub async fn confirm(actor: &User) -> laravel::Result<()> {
    atomically(async || {
        lock().await?;
        let mut account = account().await?.or_abort(404)?;

        if account.confirmed_at.is_some() {
            return Ok(());
        }

        update!(account {
            confirmed_at: laravel::now()
        })
        .await?;

        audit::created(Some(actor), AuditAction::EmailAccountConfirmed, &account).await
    })
    .await
}

pub async fn remove(actor: &User) -> laravel::Result<()> {
    atomically(async || {
        lock().await?;
        let Some(account) = account().await? else {
            return Ok(());
        };
        audit::created(Some(actor), AuditAction::EmailAccountRemoved, &account).await?;

        account.delete().await
    })
    .await
}

/// Two Admins at once wait for each other here.
async fn lock() -> laravel::Result<()> {
    companies::lock(tenancy::company().await?.id).await.map(drop)
}

async fn works_again(mut account: EmailAccount) -> laravel::Result<()> {
    update!(account {
        problem: None::<String>,
        problem_at: None,
    })
    .await
}

/// Remember why, and tell the office the first time.
async fn stopped(id: u64, trouble: Trouble) -> laravel::Result<()> {
    atomically(async || {
        let Some(mut account) = EmailAccount::query()
            .filter(EmailAccount::id.eq(id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(());
        };
        let was_known = account.problem.is_some();
        update!(account {
            problem: trouble.text(),
            problem_at: laravel::now(),
        })
        .await?;

        let Some(office) = tenancy::company().await?.contact_email.filter(|_| !was_known) else {
            return Ok(());
        };
        let alert = StaffAlert::about(
            "Your email service stopped working",
            &format!(
                "{} Guests still get their emails. Until it works again, they come from Tourkada's address.",
                trouble.text()
            ),
            &[("Check your email service".to_owned(), "/settings/email".to_owned())],
        )
        .await?;

        mail::to(office.as_str()).queue(alert).await
    })
    .await
}

/// Sends through the service of the company that the email is for. An error makes Tourkada's own service send it.
pub struct CompanyTransport;

impl Transport for CompanyTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let Some(SentFor(company_id)) = email.option()? else {
            return Err(laravel::Error::msg("the email belongs to no company"));
        };
        let company = Tenant::Company(company_id);
        let Some(account) = tenancy::within(company, usable).await? else {
            return Err(laravel::Error::msg("the company's email service is off or resting"));
        };

        match smtp::send(&(&account).into(), email).await {
            Ok(()) => {
                if account.problem.is_some() {
                    tenancy::within(company, async || works_again(account).await).await?;
                }

                Ok(SentMessage::default())
            }
            Err(trouble) => {
                if trouble != Trouble::ThisEmail {
                    tenancy::within(company, async || stopped(account.id, trouble).await).await?;
                }

                Err(laravel::Error::msg(format!("the company's email service: {trouble}")))
            }
        }
    }
}
