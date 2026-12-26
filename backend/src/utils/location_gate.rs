//! The instance's switch for maps and geocoding.
//!
//! Location's map and geocoding exist on a server only when its operator sets
//! `LOCATION_ENABLED`. Off by default. While it is off nothing changes: no
//! pack is opened, no location route answers, the page's
//! Content-Security-Policy admits no tile host, and workspaces are offered no
//! map. A workspace admin chooses for their own workspace only once it is on.

use std::sync::OnceLock;

/// The setting that turns maps and geocoding on for this server.
pub const LOCATION_ENABLED_ENV: &str = "LOCATION_ENABLED";

static ENABLED: OnceLock<bool> = OnceLock::new();

/// Whether the operator turned maps and geocoding on. Read once per process.
pub fn enabled() -> bool {
    *ENABLED.get_or_init(|| is_on(std::env::var(LOCATION_ENABLED_ENV).ok().as_deref()))
}

/// Whether a `LOCATION_ENABLED` value means on: `true`, `1`, `yes` or `on`,
/// in any case. Anything else, or no value, is off.
pub fn is_on(value: Option<&str>) -> bool {
    matches!(
        value.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        Some("1" | "true" | "yes" | "on")
    )
}

#[cfg(test)]
mod tests {
    use super::is_on;

    #[test]
    fn only_a_clear_yes_turns_it_on() {
        for v in ["1", "true", "TRUE", " yes ", "On"] {
            assert!(is_on(Some(v)), "{v}");
        }
        for v in ["", "0", "false", "off", "no", "enabled", "2"] {
            assert!(!is_on(Some(v)), "{v}");
        }
        assert!(!is_on(None));
    }
}
