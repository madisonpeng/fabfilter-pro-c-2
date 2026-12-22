//! Static build info for Fabfilter Pro C 2.

pub const BUILD_VERSION: &str  = "v3.8.25";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "2aa837d96460";
pub const BUILD_TIMESTAMP: u64 = 1723138767;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fabfilter Pro C 2", BUILD_VERSION, BUILD_CHANNEL)
}
