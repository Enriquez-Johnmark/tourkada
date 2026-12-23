use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env};

/// The company's own service, and Tourkada's own when that one fails.
pub const COMPANY_FIRST: &str = "company_first";

/// The driver that signs in at the company's own service.
pub const COMPANY: &str = "company";

#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);
    let ours = mail.default.clone();

    mail.add_mailer(COMPANY, MailerConfig::custom(COMPANY));
    mail.add_mailer(COMPANY_FIRST, MailerConfig::failover([COMPANY, ours.as_str()]));

    mail
}
