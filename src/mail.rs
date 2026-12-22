use laravel::mail::Mailable;
use laravel::prelude::*;
use laravel::url;

use crate::http::handlers::invitations;
use crate::models::User;

const INVITATION_HOURS: i64 = 72;

#[derive(Mailable)]
#[mail(subject = "You're invited to the Red Carabao staff portal")]
pub struct StaffInvitation {
    pub name: String,
    pub url: String,
    pub hours: i64,
}

impl StaffInvitation {
    pub fn new(user: &User) -> laravel::Result<Self> {
        Ok(Self {
            name: user.name.clone(),
            url: url::temporary_signed_route(
                invitations::show,
                INVITATION_HOURS.hours(),
                (user.id, user.access_version),
            )?,
            hours: INVITATION_HOURS,
        })
    }
}
