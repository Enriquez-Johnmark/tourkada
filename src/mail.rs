use laravel::mail::{Address, Mailable, Message};
use laravel::prelude::*;
use laravel::url;
use laravel::view::{data, view};

use crate::http::handlers::invitations;
use crate::models::User;
use crate::tenancy;

const INVITATION_HOURS: i64 = 72;

/// Whose name an email carries: the person's company, or Tourkada for its own team.
pub struct Sender {
    pub name: String,
    /// The first part of the web address that links in the email open.
    label: String,
    pub from: Address,
    reply_to: Option<String>,
}

impl Sender {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        if user.is_platform_admin() {
            let config = laravel::config();

            return Ok(Self {
                name: config.app.name.clone(),
                label: tenancy::PLATFORM_LABEL.to_owned(),
                from: config.mail.from.clone(),
                reply_to: None,
            });
        }

        let company = tenancy::company().await?;

        Ok(Self {
            from: company.sender(),
            name: company.name,
            label: company.slug,
            reply_to: company.contact_email,
        })
    }
}

pub struct StaffInvitation {
    pub company: String,
    pub name: String,
    pub url: String,
    pub from: Address,
    pub reply_to: Option<String>,
}

impl StaffInvitation {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        let sender = Sender::to(user).await?;

        Ok(Self {
            company: sender.name,
            name: user.name.clone(),
            url: url::temporary_signed_route(
                invitations::show,
                INVITATION_HOURS.hours(),
                (&sender.label, user.id, user.access_version),
            )?,
            from: sender.from,
            reply_to: sender.reply_to,
        })
    }
}

impl Mailable for StaffInvitation {
    fn build(&self) -> laravel::Result<Message> {
        let message = Message::new()
            .from(self.from.clone())
            .subject(format!("You're invited to the {} staff portal", self.company))
            .view(view(
                "mail.staff-invitation",
                data! { app_name => self.company, company => self.company, name => self.name, url => self.url, hours => INVITATION_HOURS },
            ));

        Ok(match &self.reply_to {
            Some(address) => message.reply_to(address),
            None => message,
        })
    }
}

/// The company's own version of the password email, so staff recognize who sent it.
pub struct PasswordLink {
    pub company: String,
    pub name: String,
    pub url: String,
    pub from: Address,
}

impl Mailable for PasswordLink {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .from(self.from.clone())
            .subject(format!("Choose a new {} password", self.company))
            .view(view(
                "mail.password-link",
                data! { app_name => self.company, company => self.company, name => self.name, url => self.url },
            )))
    }
}
