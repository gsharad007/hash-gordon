#[doc = include_str!("../docs/api/zone_address.md")]
#[must_use]
pub fn zone_address(zone: &str) -> Option<&str> {
    let addresses = zone.lines().filter_map(|line| line.strip_prefix("HostUrl="));
    addresses.map(str::trim).find(|address| web_address(address))
}

#[doc = include_str!("../docs/api/web_address.md")]
#[must_use]
pub fn web_address(address: &str) -> bool {
    address.starts_with("https://") || address.starts_with("http://")
}

#[doc = include_str!("../docs/api/shown_address.md")]
#[must_use]
pub fn shown_address(address: &str) -> String {
    let bare = address.split(['?', '#']).next().unwrap_or_default();
    let Some((scheme, rest)) = bare.split_once("://") else { return bare.to_owned() };
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let host = host.rsplit('@').next().unwrap_or_default();
    format!("{scheme}://{host}{path}")
}
