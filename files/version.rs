//! Static build info for Uad Pultec Passive Eq.

pub const BUILD_VERSION: &str  = "v2.8.4";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6d7622e46ead";
pub const BUILD_TIMESTAMP: u64 = 1754800658;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Uad Pultec Passive Eq", BUILD_VERSION, BUILD_CHANNEL)
}
