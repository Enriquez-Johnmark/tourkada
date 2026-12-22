use laravel::config::{Config, Section};

#[derive(Clone, Section)]
pub struct Tenancy {
    /// The domain under which each company gets its own address. `APP_URL`'s host when it isn't set.
    #[env("APP_DOMAIN")]
    pub domain: Option<String>,
}

impl Tenancy {
    pub fn domain(config: &Config) -> String {
        match &config.section::<Self>().domain {
            Some(domain) => domain.to_lowercase(),
            None => {
                let (_, address) = config.app.url.split_once("://").unwrap_or(("", &config.app.url));

                address.split([':', '/']).next().unwrap_or_default().to_lowercase()
            }
        }
    }
}
