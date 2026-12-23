//! Sending an email through a company's own email service. The company types the server's name, so we only ever connect
//! to a public address on a port for email, and never without encryption.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use laravel::config::app::Environment;
use laravel::mail::Email;
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

use crate::models::EmailAccount;
use crate::tenancy;

/// The port that is encrypted from the first byte. On the others, encryption starts after a greeting.
const ENCRYPTED: u16 = 465;
pub const PORTS: [u16; 3] = [ENCRYPTED, 587, 2525];

const PATIENCE: Duration = Duration::from_secs(10);

/// What signing in at a company's email service takes.
#[derive(Clone)]
pub struct Service {
    /// Who the emails come from.
    pub address: String,
    pub server: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

impl From<&EmailAccount> for Service {
    fn from(account: &EmailAccount) -> Self {
        Self {
            address: account.address.clone(),
            server: account.server.clone(),
            port: account.port.try_into().unwrap_or_default(),
            username: account.username.clone(),
            password: account.password.to_string(),
        }
    }
}

/// Why an email didn't go out. The server's own words can repeat a guest's address, so they aren't kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Trouble {
    #[error("no such server")]
    NoServer,
    #[error("no answer")]
    NoAnswer,
    #[error("no safe connection")]
    Unsafe,
    #[error("wrong user name or password")]
    SignIn,
    #[error("refused")]
    Refused,
    /// Something about this one email, such as an address that doesn't exist. The service itself works.
    #[error("this email was refused")]
    ThisEmail,
}

impl Trouble {
    /// For the people at the company.
    pub fn text(self) -> &'static str {
        match self {
            Self::NoServer => "We can't find this server. Check its name.",
            Self::NoAnswer => "The server doesn't answer. Check its name and port, or try again later.",
            Self::Unsafe => "The server has no safe connection. Try another port, or ask your email provider.",
            Self::SignIn => "Your email provider refused the user name or password.",
            Self::Refused | Self::ThisEmail => {
                "Your email provider refused to send the email. Check that you may send from this address."
            }
        }
    }
}

/// Send it from the company's own address.
pub async fn send(service: &Service, email: &Email) -> Result<(), Trouble> {
    let mime = email.to_mime().await.map_err(|_| Trouble::ThisEmail)?;
    let mime = from_address(mime, email.from().email(), &service.address).ok_or(Trouble::ThisEmail)?;
    let recipients = [email.to(), email.cc(), email.bcc()]
        .concat()
        .iter()
        .map(|address| address.email().parse())
        .collect::<Result<_, _>>()
        .map_err(|_| Trouble::ThisEmail)?;
    let sender = service.address.parse().map_err(|_| Trouble::Refused)?;
    let envelope = Envelope::new(Some(sender), recipients).map_err(|_| Trouble::ThisEmail)?;

    connection(service)
        .await?
        .send_raw(&envelope, &mime)
        .await
        .map(drop)
        .map_err(|error| trouble(&error))
}

/// The email was written for Tourkada's own address. The name in front of it stays.
fn from_address(mime: Vec<u8>, ours: &str, theirs: &str) -> Option<Vec<u8>> {
    let ours = format!("<{ours}>");
    let start = mime.windows(6).position(|bytes| bytes == b"\nFrom:")?;
    let at = start
        + mime[start..]
            .windows(ours.len())
            .position(|bytes| bytes == ours.as_bytes())?;

    Some([&mime[..at], format!("<{theirs}>").as_bytes(), &mime[at + ours.len()..]].concat())
}

async fn connection(service: &Service) -> Result<AsyncSmtpTransport<Tokio1Executor>, Trouble> {
    let port = service.port;
    let is_test = is_test_server(&service.server);
    let addresses: Vec<SocketAddr> = tokio::time::timeout(PATIENCE, tokio::net::lookup_host((&*service.server, port)))
        .await
        .map_err(|_| Trouble::NoAnswer)?
        .map_err(|_| Trouble::NoServer)?
        .collect();
    // Nobody may use us to reach into our own network...
    let address = addresses
        .iter()
        .find(|address| address.is_ipv4())
        .or(addresses.first())
        .filter(|_| is_test || addresses.iter().all(|address| is_public(address.ip())))
        .ok_or(Trouble::NoServer)?;
    let tls = || TlsParameters::new(service.server.clone()).map_err(|_| Trouble::NoServer);

    // The checked address and not the name, which could lead somewhere else a moment later...
    Ok(
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(address.ip().to_string())
            .port(port)
            .tls(match port {
                _ if is_test => Tls::None,
                ENCRYPTED => Tls::Wrapper(tls()?),
                _ => Tls::Required(tls()?),
            })
            .hello_name(ClientId::Domain(tenancy::domain()))
            .credentials(Credentials::new(service.username.clone(), service.password.clone()))
            .timeout(Some(PATIENCE))
            .build(),
    )
}

/// A program on this computer that catches emails, for tests and development.
pub fn is_test_server(server: &str) -> bool {
    server == "localhost" && laravel::config().app.env != Environment::Production
}

fn trouble(error: &lettre::transport::smtp::Error) -> Trouble {
    let Some(code) = error.status().map(u16::from) else {
        return if error.is_tls() {
            Trouble::Unsafe
        } else {
            Trouble::NoAnswer
        };
    };

    match code {
        454 | 530 | 534 | 535 | 538 => Trouble::SignIn,
        // Try again later, or a mailbox that doesn't exist...
        400..500 => Trouble::ThisEmail,
        _ if error.to_string().contains("5.1.") => Trouble::ThisEmail,
        _ => Trouble::Refused,
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();

            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_documentation()
                || a == 0
                || a >= 224
                || (a == 100 && (64..128).contains(&b))
                || (a == 192 && b == 0 && c == 0)
                || (a == 198 && (18..20).contains(&b)))
        }
        // Everything in use on the internet starts with 2 or 3. The rest of these lead to an IPv4 address...
        IpAddr::V6(ip) => ip.segments()[0] & 0xe000 == 0x2000 && !is_a_tunnel(ip),
    }
}

fn is_a_tunnel(ip: Ipv6Addr) -> bool {
    let [first, second, ..] = ip.segments();

    first == 0x2002 || (first == 0x2001 && (second == 0 || second == 0xdb8))
}

#[cfg(test)]
mod tests {
    use super::{from_address, is_public};

    #[test]
    fn a_company_can_never_reach_into_our_own_network() {
        for inside in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "192.0.0.8",
            "198.18.0.1",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "::ffff:10.0.0.5",
            "fe80::1",
            "fd00::1",
            "64:ff9b::a00:5",
            "2002:a00:5::1",
            "2001:0:1::1",
        ] {
            assert!(!is_public(inside.parse().unwrap()), "{inside}");
        }

        for outside in ["142.250.4.108", "100.128.0.1", "2404:6800:4003:c00::6c"] {
            assert!(is_public(outside.parse().unwrap()), "{outside}");
        }
    }

    #[test]
    fn only_the_address_of_the_sender_changes() {
        let email =
            b"To: <us@tourkada.test>\r\nFrom: \"Red Carabao\" <us@tourkada.test>\r\n\r\nWrite to <us@tourkada.test>";

        assert_eq!(
            from_address(email.to_vec(), "us@tourkada.test", "trips@example.com").unwrap(),
            b"To: <us@tourkada.test>\r\nFrom: \"Red Carabao\" <trips@example.com>\r\n\r\nWrite to <us@tourkada.test>"
        );
        assert!(from_address(b"To: <a@b.c>\r\n\r\n".to_vec(), "us@tourkada.test", "trips@example.com").is_none());
    }
}
