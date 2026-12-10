//! Static build info for Sidefx Houdini Fx 20 5.

pub const BUILD_VERSION: &str  = "v2.7.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a56182edcec2";
pub const BUILD_TIMESTAMP: u64 = 1792769492;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Sidefx Houdini Fx 20 5", BUILD_VERSION, BUILD_CHANNEL)
}
