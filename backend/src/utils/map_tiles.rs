//! Where maps draw their tiles from, and whether the page may load them.
//!
//! Map tiles are plain images the browser loads from `tile_base`, the
//! `TILE_BASE` setting, `https://maps.nosdesk.com` unless set. An operator
//! with their own tile server points it there; a blank value turns tiles off.
//! Tile URLs carry the tile archive's version, `tile_archive_version`
//! (`TILE_ARCHIVE_VERSION`), so a new archive is never mixed with tiles a
//! browser cached from the old one.
//!
//! Tiles exist only while the operator has location on (`LOCATION_ENABLED`,
//! `utils::location_gate`). Then the page's Content-Security-Policy adds the
//! tile host to `img-src`, which otherwise keeps to this origin's own images,
//! and `GET /api/config` tells the client where tiles are. Off, neither
//! changes at all.

/// The setting naming where tiles come from.
pub const TILE_BASE_ENV: &str = "TILE_BASE";

/// Where tiles come from when `TILE_BASE` is unset.
pub const DEFAULT_TILE_BASE: &str = "https://maps.nosdesk.com";

/// The setting naming the tile archive's version.
pub const TILE_ARCHIVE_VERSION_ENV: &str = "TILE_ARCHIVE_VERSION";

/// The tile archive `maps.nosdesk.com` serves, as its Worker names it.
pub const DEFAULT_TILE_ARCHIVE_VERSION: &str = "20261103";

/// The tile archive version from a `TILE_ARCHIVE_VERSION` value: the default
/// when unset or blank. The tile service's own rule applies, as the version
/// lands in tile URLs: lowercase letters and digits, 1 to 16 of them.
/// Anything else is logged and the default is used.
pub fn archive_version_from_setting(value: Option<&str>) -> String {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => DEFAULT_TILE_ARCHIVE_VERSION.to_string(),
        Some(v)
            if v.len() <= 16
                && v.bytes()
                    .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()) =>
        {
            v.to_string()
        }
        Some(_) => {
            tracing::error!(
                "TILE_ARCHIVE_VERSION may hold only lowercase letters and digits, at most 16, so the default is used"
            );
            DEFAULT_TILE_ARCHIVE_VERSION.to_string()
        }
    }
}

/// A parsed `tile_base`: the URL clients build tile paths on, and the origin
/// (scheme, host and port only) the page's policy names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileBase {
    base: String,
    origin: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TileBaseError {
    #[error("not a URL")]
    NotAUrl,
    #[error("must be an http or https URL")]
    Scheme,
    #[error("must name a host, with no user, password, query or fragment")]
    Shape,
}

impl TileBase {
    /// Parse a `tile_base`. Only an `https` or `http` URL with a plain host
    /// passes: its origin goes into a Content-Security-Policy, where a
    /// space, `;`, `,`, a quote or `*` would change the policy's meaning.
    pub fn parse(raw: &str) -> Result<Self, TileBaseError> {
        let raw = raw.trim();
        if raw.is_empty()
            || raw
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, ';' | ',' | '*' | '\'' | '"'))
        {
            return Err(TileBaseError::NotAUrl);
        }
        let url = url::Url::parse(raw).map_err(|_| TileBaseError::NotAUrl)?;
        if !matches!(url.scheme(), "https" | "http") {
            return Err(TileBaseError::Scheme);
        }
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(TileBaseError::Shape);
        }
        let Some(host) = url.host_str().filter(|h| !h.is_empty()) else {
            return Err(TileBaseError::Shape);
        };
        let origin = match url.port() {
            Some(port) => format!("{}://{host}:{port}", url.scheme()),
            None => format!("{}://{host}", url.scheme()),
        };
        Ok(Self {
            base: url.as_str().trim_end_matches('/').to_string(),
            origin,
        })
    }

    /// From `TILE_BASE`: the default when unset, `None` when blank (tiles
    /// off) or when the value doesn't parse, which is logged.
    pub fn from_env() -> Option<Self> {
        Self::from_setting(std::env::var(TILE_BASE_ENV).ok().as_deref())
    }

    /// As [`from_env`](Self::from_env), for a value already read.
    pub fn from_setting(value: Option<&str>) -> Option<Self> {
        let raw = match value {
            None => DEFAULT_TILE_BASE,
            Some(v) if v.trim().is_empty() => return None,
            Some(v) => v,
        };
        match Self::parse(raw) {
            Ok(base) => Some(base),
            Err(e) => {
                tracing::error!(error = %e, "TILE_BASE is not a usable URL, so map tiles are off");
                None
            }
        }
    }

    /// The URL tile paths are built on, without a trailing slash.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Scheme, host and port: what `img-src` names.
    pub fn origin(&self) -> &str {
        &self.origin
    }
}

/// The server's map settings: whether location is on, the tile host, and
/// the tile archive's version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapTiles {
    enabled: bool,
    base: Option<TileBase>,
    archive_version: String,
}

impl MapTiles {
    /// Location off: no tiles, nothing added to the page's policy.
    pub fn off() -> Self {
        Self::default()
    }

    /// Location on, with tiles from `base` (`None`: tiles off) at the
    /// default archive version.
    pub fn on(base: Option<TileBase>) -> Self {
        Self {
            enabled: true,
            base,
            archive_version: DEFAULT_TILE_ARCHIVE_VERSION.to_string(),
        }
    }

    /// The same, with tiles from archive `version` (checked as
    /// [`archive_version_from_setting`] checks it).
    pub fn with_archive_version(self, version: Option<&str>) -> Self {
        Self {
            archive_version: archive_version_from_setting(version),
            ..self
        }
    }

    /// From `LOCATION_ENABLED`, `TILE_BASE` and `TILE_ARCHIVE_VERSION`.
    /// Neither tile setting is read while location is off.
    pub fn from_env() -> Self {
        if crate::utils::location_gate::enabled() {
            Self::on(TileBase::from_env())
                .with_archive_version(std::env::var(TILE_ARCHIVE_VERSION_ENV).ok().as_deref())
        } else {
            Self::off()
        }
    }

    /// Whether location is on for this server.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Where tiles come from, while location is on and tiles aren't off.
    pub fn tile_base(&self) -> Option<&TileBase> {
        self.base.as_ref().filter(|_| self.enabled)
    }

    /// The tile archive's version, while location is on.
    pub fn archive_version(&self) -> Option<&str> {
        self.enabled.then_some(self.archive_version.as_str())
    }

    /// The origin the page's `img-src` adds: the tile host, or nothing.
    pub fn img_origin(&self) -> Option<&str> {
        self.tile_base().map(TileBase::origin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_the_nosdesk_tile_host() {
        let base = TileBase::from_setting(None).expect("default");
        assert_eq!(base.base(), "https://maps.nosdesk.com");
        assert_eq!(base.origin(), "https://maps.nosdesk.com");
    }

    #[test]
    fn blank_turns_tiles_off() {
        assert_eq!(TileBase::from_setting(Some("")), None);
        assert_eq!(TileBase::from_setting(Some("   ")), None);
    }

    #[test]
    fn the_origin_is_scheme_host_and_port_only() {
        let base = TileBase::parse("https://tiles.example.com:8443/nosdesk/").expect("parse");
        assert_eq!(base.base(), "https://tiles.example.com:8443/nosdesk");
        assert_eq!(base.origin(), "https://tiles.example.com:8443");

        let local = TileBase::parse("http://10.0.0.5").expect("parse");
        assert_eq!(local.origin(), "http://10.0.0.5");
    }

    #[test]
    fn values_that_would_change_the_policy_are_refused() {
        for raw in [
            "https://maps.nosdesk.com; script-src *",
            "https://maps.nosdesk.com https://evil.example",
            "https://*.example.com",
            "https://a.example,https://b.example",
            "'self'",
            "data:",
            "javascript:alert(1)",
            "ftp://maps.example.com",
            "https://user:pass@maps.example.com",
            "https://maps.example.com/?x=1",
            "https://maps.example.com/#x",
            "maps.nosdesk.com",
        ] {
            assert!(TileBase::parse(raw).is_err(), "{raw}");
            assert_eq!(TileBase::from_setting(Some(raw)), None, "{raw}");
        }
    }

    #[test]
    fn tiles_exist_only_while_location_is_on() {
        let off = MapTiles::off();
        assert!(!off.enabled());
        assert_eq!(off.tile_base(), None);
        assert_eq!(off.img_origin(), None);

        let on = MapTiles::on(TileBase::from_setting(None));
        assert!(on.enabled());
        assert_eq!(on.img_origin(), Some("https://maps.nosdesk.com"));

        let no_tiles = MapTiles::on(None);
        assert!(no_tiles.enabled());
        assert_eq!(no_tiles.img_origin(), None);
    }

    #[test]
    fn the_archive_version_defaults_and_refuses_what_a_url_cant_carry() {
        assert_eq!(MapTiles::off().archive_version(), None);
        assert_eq!(MapTiles::on(None).archive_version(), Some("20261103"));
        for (setting, want) in [
            (None, "20261103"),
            (Some(""), "20261103"),
            (Some(" 20270101 "), "20270101"),
            (Some("planet2027"), "planet2027"),
            (Some("Planet2027"), "20261103"),
            (Some("2027-01"), "20261103"),
            (Some("../etc"), "20261103"),
            (Some("2027 01"), "20261103"),
            (Some("a/b"), "20261103"),
        ] {
            assert_eq!(archive_version_from_setting(setting), want, "{setting:?}");
            let tiles = MapTiles::on(None).with_archive_version(setting);
            assert_eq!(tiles.archive_version(), Some(want), "{setting:?}");
        }
        assert_eq!(
            archive_version_from_setting(Some(&"9".repeat(17))),
            "20261103"
        );
    }
}
