//! Static build info for 4Ddig Data Recovery Pro 10.

pub const BUILD_VERSION: &str  = "v1.1.22";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "4c5116935376";
pub const BUILD_TIMESTAMP: u64 = 1769599464;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "4Ddig Data Recovery Pro 10", BUILD_VERSION, BUILD_CHANNEL)
}
