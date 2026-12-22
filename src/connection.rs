use std::net::IpAddr;

use laravel::prelude::*;

/// What a limit counts as one connection. Everyone with IPv6 has billions of addresses, which share their first half.
pub fn of(request: &Request) -> String {
    match request.ip().to_canonical() {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => {
            let [a, b, c, d, ..] = address.segments();

            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
    }
}
