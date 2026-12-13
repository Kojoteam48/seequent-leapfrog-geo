//! Static build info for Seequent Leapfrog Geo.

pub const BUILD_VERSION: &str  = "v1.3.6";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "a0df9cf74529";
pub const BUILD_TIMESTAMP: u64 = 1781880524;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Seequent Leapfrog Geo", BUILD_VERSION, BUILD_CHANNEL)
}
