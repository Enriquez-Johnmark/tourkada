use laravel::mail::{Address, Mailable, Message};
use laravel::prelude::*;
use laravel::url;
use laravel::view::{ViewData, data, view};

use crate::http::handlers::invitations;
use crate::models::User;
use crate::tenancy;

const INVITATION_HOURS: i64 = 72;

/// Whose name an email carries: the person's company, or Tourkada for its own team.
pub struct Sender {
    pub name: String,
    /// The first part of the web address that links in the email open.
    label: String,
    from: Address,
    reply_to: Option<String>,
    logo: Option<String>,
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
                logo: None,
            });
        }

        let company = tenancy::company().await?;

        Ok(Self {
            from: company.sender(),
            logo: company
                .logo
                .map(|file| format!("{}/pictures/{file}", tenancy::company_url(&company.slug))),
            name: company.name,
            label: company.slug,
            reply_to: company.contact_email,
        })
    }

    /// An email with the sender's name, logo and address for replies. Every email starts here.
    fn message(&self, subject: String, template: &str, mut data: ViewData) -> Message {
        data.insert("app_name", &self.name);
        data.insert("app_url", tenancy::company_url(&self.label));
        data.insert("mail_logo", &self.logo);
        data.insert("company", &self.name);

        let message = Message::new()
            .from(self.from.clone())
            .subject(subject)
            .view(view(template, data));

        match &self.reply_to {
            Some(address) => message.reply_to(address),
            None => message,
        }
    }
}

pub struct StaffInvitation {
    sender: Sender,
    name: String,
    pub url: String,
}

impl StaffInvitation {
    pub async fn to(user: &User) -> laravel::Result<Self> {
        let sender = Sender::to(user).await?;

        Ok(Self {
            name: user.name.clone(),
            url: url::temporary_signed_route(
                invitations::show,
                INVITATION_HOURS.hours(),
                (&sender.label, user.id, user.access_version),
            )?,
            sender,
        })
    }
}

impl Mailable for StaffInvitation {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("You're invited to {}", self.sender.name),
            "mail.staff-invitation",
            data! { name => self.name, url => self.url, hours => INVITATION_HOURS },
        ))
    }
}

/// The company's own version of the password email, so staff recognize who sent it.
pub struct PasswordLink {
    pub sender: Sender,
    pub name: String,
    pub url: String,
}

impl Mailable for PasswordLink {
    fn build(&self) -> laravel::Result<Message> {
        Ok(self.sender.message(
            format!("Choose a new {} password", self.sender.name),
            "mail.password-link",
            data! { name => self.name, url => self.url },
        ))
    }
}
