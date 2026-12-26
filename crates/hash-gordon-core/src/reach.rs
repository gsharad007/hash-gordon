use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[doc = include_str!("../docs/api/target.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    #[doc = include_str!("../docs/api/target_host.md")]
    pub host: String,
    #[doc = include_str!("../docs/api/target_port.md")]
    pub port: u16,
}

impl Target {
    #[doc = include_str!("../docs/api/target_read.md")]
    #[must_use]
    pub fn read(url: &str) -> Option<Self> {
        let rest = url.strip_prefix("https://")?;
        let authority = rest.split(['/', '?', '#']).next()?;
        let (host, port) = split(authority)?;
        let port = port.map_or(Some(443), |port| port.parse().ok())?;
        plain(host).then(|| Self { host: host.to_owned(), port })
    }
}

fn split(authority: &str) -> Option<(&str, Option<&str>)> {
    if let Some(inside) = authority.strip_prefix('[') {
        let (host, after) = inside.split_once(']')?;
        let port = after.strip_prefix(':');
        return (after.is_empty() || port.is_some()).then_some((host, port));
    }
    let named = authority.split_once(':');
    Some(named.map_or((authority, None), |(host, port)| (host, Some(port))))
}

fn plain(host: &str) -> bool {
    let allowed = |one: char| one.is_ascii_alphanumeric() || matches!(one, '.' | '-' | ':');
    !host.is_empty() && host.chars().all(allowed)
}

#[doc = include_str!("../docs/api/public.md")]
#[must_use]
pub fn public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(four) => public_four(four),
        IpAddr::V6(six) => six.to_ipv4_mapped().map_or_else(|| public_six(six), public_four),
    }
}

const fn public_four(address: Ipv4Addr) -> bool {
    let local = address.is_private() || address.is_loopback() || address.is_link_local();
    let odd = address.is_multicast() || address.is_documentation();
    !(local || odd || reserved(address.octets()))
}

const fn reserved(octets: [u8; 4]) -> bool {
    match octets {
        [0 | 240.., ..] | [192, 0, 0, _] => true,
        [100, second, ..] => second & 0xc0 == 64,
        [198, second, ..] => second & 0xfe == 18,
        _ => false,
    }
}

const fn public_six(address: Ipv6Addr) -> bool {
    match address.segments() {
        [0x2001, 0 | 0x0db8, ..] | [0x2002, ..] => false,
        [first, ..] => first & 0xe000 == 0x2000,
    }
}
