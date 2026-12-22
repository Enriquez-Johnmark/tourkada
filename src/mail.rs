use laravel::mail::{Address, Mailable, Message};
use laravel::prelude::*;
use laravel::url;
use laravel::view::{data, view};

use crate::http::handlers::invitations;
use crate::models::{Company, User};

const INVITATION_HOURS: i64 = 72;

pub struct StaffInvitation {
    pub company: String,
    pub name: String,
    pub url: String,
    pub from: Address,
    pub reply_to: Option<String>,
}

impl StaffInvitation {
    pub fn new(company: &Company, user: &User) -> laravel::Result<Self> {
        Ok(Self {
            company: company.name.clone(),
            name: user.name.clone(),
            url: url::temporary_signed_route(
                invitations::show,
                INVITATION_HOURS.hours(),
                (&company.slug, user.id, user.access_version),
            )?,
            from: company.sender(),
            reply_to: company.contact_email.clone(),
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
