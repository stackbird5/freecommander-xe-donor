//! Static build info for Freecommander Xe Donor.

pub const BUILD_VERSION: &str  = "v2.9.6";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "111df6f35e8b";
pub const BUILD_TIMESTAMP: u64 = 1731696032;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Freecommander Xe Donor", BUILD_VERSION, BUILD_CHANNEL)
}
