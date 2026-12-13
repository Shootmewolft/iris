use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use thiserror::Error;

const LOCALHOST: &str = "localhost";
const MDNS_SUFFIX: &str = ".local";
const IPV6_UNIQUE_LOCAL_MASK: u16 = 0xfe00;
const IPV6_UNIQUE_LOCAL_PREFIX: u16 = 0xfc00;
const IPV6_LINK_LOCAL_MASK: u16 = 0xffc0;
const IPV6_LINK_LOCAL_PREFIX: u16 = 0xfe80;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PrivacyError {
    #[error("host is on the local network and LAN engines are not allowed")]
    LanHostNotAllowed { host: String },
    #[error("host is outside the local network")]
    PublicHostNotAllowed { host: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HostScope {
    Loopback,
    Lan,
    Public,
}

pub fn check_endpoint_host(host: &str, allow_lan: bool) -> Result<(), PrivacyError> {
    match host_scope(host) {
        HostScope::Loopback => Ok(()),
        HostScope::Lan if allow_lan => Ok(()),
        HostScope::Lan => Err(PrivacyError::LanHostNotAllowed {
            host: host.to_owned(),
        }),
        HostScope::Public => Err(PrivacyError::PublicHostNotAllowed {
            host: host.to_owned(),
        }),
    }
}

fn host_scope(host: &str) -> HostScope {
    let bare = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    match bare.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ipv4_scope(ip),
        Ok(IpAddr::V6(ip)) => ipv6_scope(ip),
        Err(_) => name_scope(&bare),
    }
}

fn ipv4_scope(ip: Ipv4Addr) -> HostScope {
    if ip.is_loopback() {
        HostScope::Loopback
    } else if ip.is_private() || ip.is_link_local() {
        HostScope::Lan
    } else {
        HostScope::Public
    }
}

fn ipv6_scope(ip: Ipv6Addr) -> HostScope {
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return ipv4_scope(mapped);
    }
    let first = ip.segments()[0];
    if ip.is_loopback() {
        HostScope::Loopback
    } else if first & IPV6_UNIQUE_LOCAL_MASK == IPV6_UNIQUE_LOCAL_PREFIX
        || first & IPV6_LINK_LOCAL_MASK == IPV6_LINK_LOCAL_PREFIX
    {
        HostScope::Lan
    } else {
        HostScope::Public
    }
}

fn name_scope(name: &str) -> HostScope {
    let name = name.trim_end_matches('.');
    if name == LOCALHOST || name.ends_with(&format!(".{LOCALHOST}")) {
        HostScope::Loopback
    } else if name.ends_with(MDNS_SUFFIX) || (!name.is_empty() && !name.contains('.')) {
        HostScope::Lan
    } else {
        HostScope::Public
    }
}
