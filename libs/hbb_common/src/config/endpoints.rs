// The only source of ID and relay destinations is the local network settings.
// Always return host:port, including brackets around IPv6 literals.
use std::net::Ipv6Addr;

pub const RENDEZVOUS_PORT: i32 = 21116;
pub const RELAY_PORT: i32 = 21117;

fn parse(input: &str, default_port: u16) -> Option<(String, u16)> {
    let input = input.trim();
    if let Ok(ip) = input.parse::<Ipv6Addr>() {
        return Some((format!("[{ip}]"), default_port));
    }
    if input.starts_with('[') {
        let (ip, rest) = input.strip_prefix('[')?.split_once(']')?;
        let ip = ip.parse::<Ipv6Addr>().ok()?;
        let port = if rest.is_empty() {
            default_port
        } else {
            rest.strip_prefix(':')?.parse().ok()?
        };
        return (port != 0).then(|| (format!("[{ip}]"), port));
    }
    let (host, port) = match input.split_once(':') {
        Some((host, port)) => (host, port.parse::<u16>().ok()?),
        None => (input, default_port),
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if port == 0
        || host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        || host == "public"
        || host == "rustdesk.com"
        || host.ends_with(".rustdesk.com")
    {
        return None;
    }
    Some((host, port))
}

pub fn id(input: &str) -> Option<String> {
    let (host, port) = parse(input, RENDEZVOUS_PORT as u16)?;
    Some(format!("{host}:{port}"))
}

pub fn relay(id_input: &str, relay_input: &str) -> Option<String> {
    let (host, port) = parse(id_input, RENDEZVOUS_PORT as u16)?;
    let (host, port) = if relay_input.trim().is_empty() {
        (host, port.checked_add(1)?)
    } else {
        parse(relay_input, RELAY_PORT as u16)?
    };
    Some(format!("{host}:{port}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_id_or_public_host_disables_routing() {
        for bad in [
            "",
            "  ",
            "public",
            "RustDesk.com",
            "x.RUSTDESK.com.:21116",
            "a@b",
            "a:0",
            "a:65536",
            "https://a",
        ] {
            assert_eq!(id(bad), None);
            assert_eq!(relay(bad, "relay.example"), None);
        }
        assert_eq!(relay("id.example", "x.RustDesk.Com.:21117"), None);
        assert_eq!(relay("id.example", "bad:port"), None);
    }

    #[test]
    fn same_host_uses_next_port_without_wraparound() {
        assert_eq!(relay("id.example", "").as_deref(), Some("id.example:21117"));
        assert_eq!(
            relay("10.1.2.3:30000", "").as_deref(),
            Some("10.1.2.3:30001")
        );
        assert_eq!(relay("::1", "").as_deref(), Some("[::1]:21117"));
        assert_eq!(relay("[::1]:5000", "").as_deref(), Some("[::1]:5001"));
        assert_eq!(relay("a:65535", ""), None);
    }

    #[test]
    fn explicitly_configured_relay_wins() {
        assert_eq!(
            relay("id.example:30000", "relay.example").as_deref(),
            Some("relay.example:21117")
        );
        assert_eq!(
            relay("id.example", "relay.example:23001").as_deref(),
            Some("relay.example:23001")
        );
    }
}
