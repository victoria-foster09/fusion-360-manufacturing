//! Static build info for Fusion 360 Manufacturing.

pub const BUILD_VERSION: &str  = "v4.8.25";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6fa8731d0b05";
pub const BUILD_TIMESTAMP: u64 = 1788272695;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fusion 360 Manufacturing", BUILD_VERSION, BUILD_CHANNEL)
}
